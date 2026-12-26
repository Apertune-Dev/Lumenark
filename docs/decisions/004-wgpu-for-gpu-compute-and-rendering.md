# ADR-004: wgpu for GPU Compute and Rendering

**Status:** Accepted
**Date:** 2025-01 (spec phase)

## Context
Image processing must be GPU-accelerated across NVIDIA, AMD, Intel, and
Apple Silicon on Linux, macOS, and Windows.

## Decision
Use `wgpu` as the GPU abstraction layer. All image operations implemented
as WGSL compute shaders.

## Rationale
- **Cross-vendor:** Single API across Vulkan, Metal, DirectX 12, OpenGL ES
- **Cross-platform:** Works on all target platforms
- **Modern:** WebGPU-standard API, well-designed, safe
- **egui compatibility:** egui already uses wgpu — shared context
- **Rust-native:** Pure Rust, no C dependencies
- **Community:** Active development, good documentation

## Alternatives Considered
- **CUDA:** NVIDIA-only. Rejected.
- **OpenCL:** Declining support, especially on macOS. Rejected.
- **Vulkan directly:** Too low-level, massive boilerplate. Rejected.
- **Metal only:** Apple-only. Rejected.
- **DirectX 12 only:** Windows-only. Rejected.

## Consequences
- WGSL shaders need to be written and maintained
- Some vendor-specific optimizations may not be accessible
- Need CPU fallback (SIMD) for systems without compatible GPUs
- Shader compilation adds to build time
