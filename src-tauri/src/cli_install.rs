use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::{symlink, PermissionsExt},
    path::{Path, PathBuf},
};

use crate::integrations::{application_data_dir, atomic_write, is_executable, read_optional};

const BEGIN: &str = "# >>> Beluga CLI >>>\n";
const END: &str = "# <<< Beluga CLI <<<\n";
const PATH_BLOCK: &str = "# >>> Beluga CLI >>>\ncase \":${PATH-}:\" in\n  *\":$HOME/.local/bin:\"*) ;;\n  *) export PATH=\"${PATH:+$PATH:}$HOME/.local/bin\" ;;\nesac\n# <<< Beluga CLI <<<\n";

fn installed_binary(home: &Path) -> PathBuf {
    application_data_dir(home).join("bin/beluga")
}

fn command_link(home: &Path) -> PathBuf {
    home.join(".local/bin/beluga")
}

fn startup_path(home: &Path, root: &Path) -> Result<PathBuf, String> {
    let startup_dir = std::env::var_os("ZDOTDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.to_path_buf());
    let startup = startup_dir.join(".zshrc");
    let startup = match fs::symlink_metadata(&startup) {
        Ok(_) => startup.canonicalize().map_err(|error| error.to_string())?,
        Err(error) if error.kind() == ErrorKind::NotFound => startup_dir
            .canonicalize()
            .map_err(|error| error.to_string())?
            .join(".zshrc"),
        Err(error) => return Err(error.to_string()),
    };
    if !startup.starts_with(root) {
        return Err("The zsh startup file is outside your home directory. Add ~/.local/bin to PATH manually.".into());
    }
    Ok(startup)
}

fn has_path_block(text: &str) -> bool {
    text.matches(BEGIN).count() == 1 && text.matches(END).count() == 1 && text.contains(PATH_BLOCK)
}

pub(crate) fn is_installed(home: &Path, helper: &Path) -> bool {
    let binary = installed_binary(home);
    if !fs::read_link(command_link(home)).is_ok_and(|target| target == binary)
        || !fs::symlink_metadata(&binary).is_ok_and(|metadata| metadata.is_file())
        || !is_executable(&binary)
    {
        return false;
    }
    let Ok(root) = home.canonicalize() else {
        return false;
    };
    let Ok(startup) = startup_path(home, &root) else {
        return false;
    };
    let Ok(Some(contents)) = read_optional(&startup) else {
        return false;
    };
    if !std::str::from_utf8(&contents).is_ok_and(has_path_block) {
        return false;
    }
    let Ok(bundled) = fs::read(helper) else {
        return false;
    };
    read_optional(&binary).is_ok_and(|current| current.as_deref() == Some(bundled.as_slice()))
}

pub(crate) fn install(home: &Path, helper: &Path) -> Result<(), String> {
    if !is_executable(helper) {
        return Err(
            "The Beluga terminal helper is missing or is not executable. Reinstall Beluga.".into(),
        );
    }
    let root = home.canonicalize().map_err(|error| error.to_string())?;
    let data = application_data_dir(home);
    let installed = installed_binary(home);
    let link = command_link(home);
    let link_exists = match fs::read_link(&link) {
        Ok(target) if target == installed => true,
        Err(error) if error.kind() == ErrorKind::NotFound => false,
        _ => return Err(format!("A command already exists at {}. Choose a different location for that command and try again.", link.display())),
    };

    let startup = startup_path(home, &root)?;
    let original = read_optional(&startup)?;
    let text = std::str::from_utf8(original.as_deref().unwrap_or_default())
        .map_err(|_| "The zsh startup file is not valid UTF-8.")?;
    let changed = if text.contains(BEGIN.trim_end()) || text.contains(END.trim_end()) {
        if !has_path_block(text) {
            return Err(format!("The Beluga CLI block in {} has been edited. Review it before reinstalling the command.", startup.display()));
        }
        None
    } else {
        let separator = if text.is_empty() || text.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        Some(format!("{text}{separator}{PATH_BLOCK}"))
    };

    for path in [
        home.join("Library"),
        home.join("Library/Application Support"),
        data.clone(),
        data.join("bin"),
        home.join(".local"),
        home.join(".local/bin"),
    ] {
        match fs::create_dir(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.to_string()),
        }
        if !path.is_dir()
            || !path
                .canonicalize()
                .is_ok_and(|path| path.starts_with(&root))
        {
            return Err(format!(
                "{} is not a directory inside your home directory.",
                path.display()
            ));
        }
    }
    if changed.is_some() {
        if let Some(bytes) = &original {
            let backups = data.join("backups");
            fs::create_dir_all(&backups).map_err(|error| error.to_string())?;
            if !backups
                .canonicalize()
                .is_ok_and(|path| path.starts_with(&root))
            {
                return Err("The Beluga backup directory is outside your home directory.".into());
            }
            atomic_write(
                &backups.join(format!("zshrc-{}", uuid::Uuid::new_v4())),
                bytes,
                0o600,
            )?;
        }
    }
    match fs::symlink_metadata(&installed) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(format!("{} is not a regular file.", installed.display())),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.to_string()),
    }
    let executable = fs::read(helper).map_err(|error| error.to_string())?;
    if !is_executable(&installed)
        || read_optional(&installed)?.as_deref() != Some(executable.as_slice())
    {
        atomic_write(&installed, &executable, 0o700)?;
    }
    if !link_exists {
        symlink(&installed, &link)
            .map_err(|error| format!("Could not install {}. {error}", link.display()))?;
    }

    if let Some(updated) = changed {
        let result = (|| {
            if read_optional(&startup)? != original {
                return Err("The zsh startup file changed during installation. Try again.".into());
            }
            let mode = fs::metadata(&startup)
                .map(|metadata| metadata.permissions().mode() & 0o777)
                .unwrap_or(0o600);
            atomic_write(&startup, updated.as_bytes(), mode)
        })();
        if result.is_err()
            && !link_exists
            && fs::read_link(&link).is_ok_and(|target| target == installed)
        {
            let _ = fs::remove_file(&link);
        }
        result?;
    }
    Ok(())
}
