use anyhow::{Result, anyhow};
use std::fs;
use std::path::Path;

#[cfg(unix)]
use std::os::unix::fs::symlink;

#[cfg(windows)]
use std::os::windows::fs::symlink_dir;

pub async fn handle_storage_link_command() -> Result<()> {
    println!("🔗 Creating storage symbolic link...");

    let storage_path = "./storage/app/public";
    let public_path = "./public/storage";

    // Ensure storage directory exists
    if !Path::new(storage_path).exists() {
        println!("📁 Creating storage directory: {}", storage_path);
        fs::create_dir_all(storage_path)?;
    }

    // Ensure public directory exists
    if !Path::new("./public").exists() {
        println!("📁 Creating public directory");
        fs::create_dir_all("./public")?;
    }

    // Remove existing symlink if it exists
    if Path::new(public_path).exists() {
        println!("🗑️  Removing existing storage link...");
        if Path::new(public_path).is_symlink() {
            fs::remove_file(public_path)?;
        } else if Path::new(public_path).is_dir() {
            return Err(anyhow!(
                "Cannot create symlink: {} is a regular directory, not a symlink",
                public_path
            ));
        }
    }

    // Create the symlink
    #[cfg(unix)]
    {
        let absolute_storage = fs::canonicalize(storage_path)?;
        symlink(&absolute_storage, public_path)?;
        println!("✅ Symbolic link created successfully!");
        println!("   {} -> {}", public_path, absolute_storage.display());
    }

    #[cfg(windows)]
    {
        let absolute_storage = fs::canonicalize(storage_path)?;
        symlink_dir(&absolute_storage, public_path)?;
        println!("✅ Symbolic link created successfully!");
        println!("   {} -> {}", public_path, absolute_storage.display());
    }

    #[cfg(not(any(unix, windows)))]
    {
        return Err(anyhow!("Symbolic links are not supported on this platform"));
    }

    println!();
    println!("💡 Files stored in storage/app/public are now accessible via /storage URL");

    Ok(())
}

pub async fn handle_storage_unlink_command() -> Result<()> {
    println!("🔓 Removing storage symbolic link...");

    let public_path = "./public/storage";

    if Path::new(public_path).exists() {
        if Path::new(public_path).is_symlink() {
            fs::remove_file(public_path)?;
            println!("✅ Storage symbolic link removed successfully!");
        } else {
            return Err(anyhow!(
                "{} is not a symbolic link. Refusing to remove it for safety.",
                public_path
            ));
        }
    } else {
        println!("⚠️  Storage link does not exist at {}", public_path);
    }

    Ok(())
}
