//! Shader source code: built into the app, and read from disk in debug builds.

macro_rules! shaders {
    ($($name:literal),*) => {
        [$(($name, include_str!(concat!("shaders/", $name, ".wgsl")))),*]
    };
}

const EMBEDDED: [(&str, &str); 13] = shaders!(
    "common",
    "sample",
    "combine",
    "grade",
    "effects",
    "defringe",
    "denoise",
    "sharpen",
    "reveal",
    "display",
    "brighten",
    "halve",
    "histogram"
);

#[derive(Debug, Clone, PartialEq)]
pub struct ShaderSources(Vec<(&'static str, String)>);

impl ShaderSources {
    /// The sources this app was built with.
    pub fn embedded() -> Self {
        Self(EMBEDDED.map(|(name, code)| (name, code.to_string())).into())
    }

    /// The sources in a folder, which may have changed since the build.
    #[cfg(debug_assertions)]
    pub fn read(folder: &std::path::Path) -> std::io::Result<Self> {
        EMBEDDED
            .iter()
            .map(|(name, _)| {
                let code = std::fs::read_to_string(folder.join(format!("{name}.wgsl")))?;
                Ok((*name, code))
            })
            .collect::<std::io::Result<_>>()
            .map(Self)
    }

    /// Code of one shader, including the shared functions.
    pub fn code(&self, name: &str) -> String {
        self.0
            .iter()
            .filter(|(other, _)| {
                *other == "common"
                    || *other == name
                    // A part of it in its own file.
                    || (name == "combine" && ["grade", "effects"].contains(other))
            })
            .map(|(_, code)| code.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
