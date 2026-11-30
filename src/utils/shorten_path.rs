use std::path::Path;

/// Converts an absolute path into a shorter display path.
///
/// Replaces the user's home directory with `~` when the path
/// is located inside the home directory.
///
/// # Arguments
///
/// * `path` - The path to shorten.
///
/// # Returns
///
/// A shortened path as a `String`.
///
/// # Examples
///
/// ```
/// let path = "/home/user/Documents/ducky-cli";
/// // Display as: ~/Documents/ducky-cli
/// ```
pub fn shorten_path(path: &Path) -> String {
    let Some(home) = dirs::home_dir() else {
        return path.display().to_string();
    };

    if path == home {
        return "~".to_string();
    }

    match path.strip_prefix(&home) {
        Ok(relative) => format!("~/{}", relative.display()),
        Err(_) => path.display().to_string(),
    }
}
