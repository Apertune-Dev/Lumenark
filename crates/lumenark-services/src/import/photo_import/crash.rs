//! Places where tests let an import crash, or change something behind its back.

/// How far the import of a file came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reached {
    /// A part of a file is read, to hash or to copy it.
    Reading,
    /// The copy has a name, but no content.
    Reserved,
    Copied,
    /// The library has the file.
    Committed,
    /// The source is deleted next.
    Removing,
    /// The source is deleted, but not its sidecars.
    Removed,
}

#[cfg(not(test))]
pub(crate) fn reached(_: Reached) {}

#[cfg(test)]
type Hook = Box<dyn FnMut(Reached)>;

#[cfg(test)]
thread_local! {
    static HOOK: std::cell::RefCell<Option<Hook>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn reached(place: Reached) {
    // Taken out, because it can panic.
    if let Some(mut hook) = HOOK.take() {
        hook(place);
        HOOK.set(Some(hook));
    }
}

/// Call `hook` at each place while `run` runs on this thread.
#[cfg(test)]
pub(crate) fn with_hook<T>(hook: impl FnMut(Reached) + 'static, run: impl FnOnce() -> T) -> T {
    HOOK.set(Some(Box::new(hook)));
    let result = run();
    HOOK.set(None);
    result
}
