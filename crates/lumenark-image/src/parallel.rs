//! Work on images with all CPU cores.

use std::num::NonZero;

/// Call `f` with the number and content of every row.
///
/// The last argument of `f` is scratch space that is reused between rows.
pub fn for_each_row<T: Send, S: Default>(
    pixels: &mut [T],
    width: u32,
    f: impl Fn(u32, &mut [T], &mut S) + Sync,
) {
    let width = width as usize;
    if pixels.is_empty() || width == 0 {
        return;
    }
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let rows_per_thread = (pixels.len() / width).div_ceil(threads);

    std::thread::scope(|scope| {
        for (index, rows) in pixels.chunks_mut(width * rows_per_thread).enumerate() {
            let f = &f;
            scope.spawn(move || {
                let mut scratch = S::default();
                for (row, pixels) in rows.chunks_mut(width).enumerate() {
                    f((index * rows_per_thread + row) as u32, pixels, &mut scratch);
                }
            });
        }
    });
}

/// Split `items` into one part per CPU core and collect what `f` returns for each.
pub fn for_each_part<T: Sync, R: Send>(items: &[T], f: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
    let size = items.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let f = &f;
        let workers: Vec<_> = items
            .chunks(size)
            .map(|part| scope.spawn(move || f(part)))
            .collect();
        workers
            .into_iter()
            .map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    })
}

/// Run two calculations at the same time.
pub fn both<A: Send, B>(a: impl FnOnce() -> A + Send, b: impl FnOnce() -> B) -> (A, B) {
    std::thread::scope(|scope| {
        let a = scope.spawn(a);
        let b = b();
        let a = a.join();
        (
            a.unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            b,
        )
    })
}
