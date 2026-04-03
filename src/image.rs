//! Container image builder configuration.

use serde::{Deserialize, Serialize};

/// Defines the container image for a function.
///
/// # Examples
///
/// ```
/// use wistfare::Image;
///
/// let image = Image::new()
///     .python_version("3.11")
///     .python_packages(vec!["torch".into(), "transformers".into()])
///     .cuda_version("12.4");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Image {
    /// Python version to use.
    #[serde(default = "default_python_version")]
    python_version: String,

    /// Python packages to install.
    #[serde(default)]
    python_packages: Vec<String>,

    /// System-level packages to install.
    #[serde(default)]
    system_packages: Vec<String>,

    /// CUDA version for GPU support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cuda_version: Option<String>,

    /// Base Docker image override.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base_image: Option<String>,

    /// Raw Dockerfile content.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dockerfile: Option<String>,

    /// Additional shell commands to run during build.
    #[serde(default)]
    commands: Vec<String>,
}

fn default_python_version() -> String {
    "3.11".to_string()
}

impl Image {
    /// Create a new image with default settings.
    pub fn new() -> Self {
        Self {
            python_version: default_python_version(),
            ..Default::default()
        }
    }

    /// Set the Python version.
    pub fn python_version(mut self, version: &str) -> Self {
        self.python_version = version.to_string();
        self
    }

    /// Set the Python packages to install.
    pub fn python_packages(mut self, packages: Vec<String>) -> Self {
        self.python_packages = packages;
        self
    }

    /// Add Python packages to the existing list.
    pub fn add_python_packages(mut self, packages: &[&str]) -> Self {
        self.python_packages
            .extend(packages.iter().map(|s| s.to_string()));
        self
    }

    /// Set the system packages to install.
    pub fn system_packages(mut self, packages: Vec<String>) -> Self {
        self.system_packages = packages;
        self
    }

    /// Add system packages to the existing list.
    pub fn add_system_packages(mut self, packages: &[&str]) -> Self {
        self.system_packages
            .extend(packages.iter().map(|s| s.to_string()));
        self
    }

    /// Set the CUDA version for GPU support.
    pub fn cuda_version(mut self, version: &str) -> Self {
        self.cuda_version = Some(version.to_string());
        self
    }

    /// Set a custom base Docker image.
    pub fn base_image(mut self, image: &str) -> Self {
        self.base_image = Some(image.to_string());
        self
    }

    /// Set raw Dockerfile content (overrides other image settings).
    pub fn dockerfile(mut self, content: &str) -> Self {
        self.dockerfile = Some(content.to_string());
        self
    }

    /// Set additional shell commands to run during image build.
    pub fn commands(mut self, commands: Vec<String>) -> Self {
        self.commands = commands;
        self
    }

    /// Add shell commands to the existing list.
    pub fn add_commands(mut self, commands: &[&str]) -> Self {
        self.commands
            .extend(commands.iter().map(|s| s.to_string()));
        self
    }
}
