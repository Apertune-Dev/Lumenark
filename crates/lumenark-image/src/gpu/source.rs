//! A photo uploaded to the GPU.

use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use crate::linear_image::{LinearImage, Pixel};
use crate::repair::{Area, Patch, Patched, changed_areas};

use super::pipelines::{Pipelines, WORKING_FORMAT};

/// A photo in GPU memory with mipmaps.
///
/// Photos larger than the texture size limit are cut into equal tiles, stored
/// as layers of one texture. Tile sizes are powers of two, so that tiles stay
/// aligned with each other in every mipmap level.
pub struct GpuSource {
    pub(super) texture: wgpu::Texture,
    pub(super) size: [u32; 2],
    pub(super) tile_size: [u32; 2],
    /// The patches that the texture contains.
    patches: RwLock<Vec<Arc<Patch>>>,
}

/// Keeps the patches of a photo as they are.
pub type ShownPatches<'a> = RwLockReadGuard<'a, Vec<Arc<Patch>>>;

/// Tile size for photos that do not fit into one texture.
const TILE_SIZE: u32 = 4096;

/// Most bytes to copy at once. Buffers have a size limit, which large photos exceed.
const UPLOAD_SIZE: usize = 64 << 20;

impl GpuSource {
    /// Width and height of the photo in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    pub(super) fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
        image: &LinearImage,
    ) -> Self {
        let size = [image.width(), image.height()];
        let limit = device.limits().max_texture_dimension_2d;
        let tile_size = if size.iter().all(|side| *side <= limit) {
            size
        } else {
            [TILE_SIZE.min(limit); 2]
        };
        Self::upload_tiles(device, queue, pipelines, image, tile_size)
    }

    /// Upload with a given tile size: the photo size, or a power of two.
    pub(super) fn upload_tiles(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
        image: &LinearImage,
        tile_size: [u32; 2],
    ) -> Self {
        let size = [image.width(), image.height()];
        let [columns, rows] = [0, 1].map(|axis| size[axis].div_ceil(tile_size[axis]));
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("photo"),
            size: wgpu::Extent3d {
                width: tile_size[0],
                height: tile_size[1],
                depth_or_array_layers: columns * rows,
            },
            mip_level_count: tile_size[0].max(tile_size[1]).ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: WORKING_FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });

        for row in 0..rows {
            for column in 0..columns {
                let [x, y] = [column * tile_size[0], row * tile_size[1]];
                let width = tile_size[0].min(size[0] - x);
                let height = tile_size[1].min(size[1] - y);
                let rows_at_once = (UPLOAD_SIZE / (size[0] as usize * size_of::<Pixel>())).max(1);
                for top in (0..height).step_by(rows_at_once) {
                    let first = (y + top) as usize * size[0] as usize + x as usize;
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d {
                                x: 0,
                                y: top,
                                z: row * columns + column,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        bytemuck::cast_slice(&image.pixels()[first..]),
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(size[0] * size_of::<Pixel>() as u32),
                            rows_per_image: None,
                        },
                        wgpu::Extent3d {
                            width,
                            height: (height - top).min(rows_at_once as u32),
                            depth_or_array_layers: 1,
                        },
                    );
                    // Starts copying, so that the memory for it can be used again.
                    queue.submit([]);
                }
            }
        }

        let source = Self {
            texture,
            size,
            tile_size,
            patches: RwLock::default(),
        };
        source.draw_mipmaps(device, queue, pipelines, None);
        source
    }

    /// Make the texture contain exactly these patches of the photo `original`.
    ///
    /// Work that is submitted while the result is kept sees them.
    pub(super) fn show_patches(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
        original: &LinearImage,
        patches: &[Arc<Patch>],
    ) -> ShownPatches<'_> {
        let shown = self.patches.read().unwrap_or_else(PoisonError::into_inner);
        if changed_areas(&shown, patches).is_empty() {
            return shown;
        }
        drop(shown);
        let mut shown = self.patches.write().unwrap_or_else(PoisonError::into_inner);
        for area in changed_areas(&shown, patches) {
            let patched = Patched::new(original, patches, &area);
            for (layer, tile) in (0..).zip(self.tiles()) {
                if let Some(part) = area.intersection(&tile) {
                    let place = Area {
                        start: [0, 1].map(|axis| part.start[axis] - tile.start[axis]),
                        end: [0, 1].map(|axis| part.end[axis] - tile.start[axis]),
                    };
                    self.write(queue, layer, &place, &patched.copy(&part));
                    self.draw_mipmaps(device, queue, pipelines, Some((layer, place)));
                }
            }
        }
        *shown = patches.to_vec();
        RwLockWriteGuard::downgrade(shown)
    }

    /// The parts of the photo in the layers of the texture.
    fn tiles(&self) -> impl Iterator<Item = Area> {
        let [columns, rows] = [0, 1].map(|axis| self.size[axis].div_ceil(self.tile_size[axis]));
        (0..rows).flat_map(move |row| {
            (0..columns).map(move |column| {
                let start = [column * self.tile_size[0], row * self.tile_size[1]];
                let end =
                    [0, 1].map(|axis| (start[axis] + self.tile_size[axis]).min(self.size[axis]));
                Area { start, end }
            })
        })
    }

    fn write(&self, queue: &wgpu::Queue, layer: u32, place: &Area, content: &LinearImage) {
        let [width, height] = place.size();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: place.start[0],
                    y: place.start[1],
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            bytemuck::cast_slice(content.pixels()),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width * size_of::<Pixel>() as u32),
                rows_per_image: None,
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Average the levels above for all smaller ones. `changed` is a layer, and the part of
    /// it that is different from before.
    fn draw_mipmaps(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        pipelines: &Pipelines,
        changed: Option<(u32, Area)>,
    ) {
        let mut encoder = device.create_command_encoder(&Default::default());
        let layers = match changed {
            Some((layer, _)) => layer..layer + 1,
            None => 0..self.texture.depth_or_array_layers(),
        };
        for layer in layers {
            let mut area = changed.map(|(_, area)| area);
            let view = |level| {
                self.texture.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            };
            for level in 1..self.texture.mip_level_count() {
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("halve"),
                    layout: &pipelines.halve.get_bind_group_layout(0),
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view(level - 1)),
                    }],
                });
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("halve"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view(level),
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: match area {
                                Some(_) => wgpu::LoadOp::Load,
                                None => wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            },
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                });
                if let Some(area) = &mut area {
                    let size = self.tile_size.map(|side| (side >> level).max(1));
                    *area = area.halved(size.into());
                    let [width, height] = area.size();
                    pass.set_scissor_rect(area.start[0], area.start[1], width, height);
                }
                pass.set_pipeline(&pipelines.halve);
                pass.set_bind_group(0, &bind_group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        queue.submit([encoder.finish()]);
    }
}
