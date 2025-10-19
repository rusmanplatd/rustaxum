use anyhow::Result;
use std::fs;
use std::path::Path;

pub async fn handle_cache_clear_command() -> Result<()> {
    println!("🧹 Clearing application cache...");

    let cache_dir = "./storage/framework/cache";

    if Path::new(cache_dir).exists() {
        let entries = fs::read_dir(cache_dir)?;
        let mut count = 0;

        for entry in entries {
            if let Ok(entry) = entry {
                if entry.path().is_file() {
                    fs::remove_file(entry.path())?;
                    count += 1;
                }
            }
        }

        println!("✅ Cache cleared successfully! ({} files removed)", count);
    } else {
        println!("⚠️  Cache directory does not exist. Creating it...");
        fs::create_dir_all(cache_dir)?;
        println!("✅ Cache directory created!");
    }

    Ok(())
}

pub async fn handle_cache_forget_command(key: String) -> Result<()> {
    println!("🗑️  Forgetting cache key: {}", key);

    let cache_file = format!("./storage/framework/cache/{}", key);

    if Path::new(&cache_file).exists() {
        fs::remove_file(&cache_file)?;
        println!("✅ Cache key '{}' removed successfully!", key);
    } else {
        println!("⚠️  Cache key '{}' not found.", key);
    }

    Ok(())
}

pub async fn handle_route_cache_command() -> Result<()> {
    println!("📦 Caching routes...");

    let cache_dir = "./storage/framework/cache";
    fs::create_dir_all(cache_dir)?;

    let routes_cache_file = format!("{}/routes.cache", cache_dir);

    // Generate route cache by parsing route files
    let routes_info = crate::cli::commands::route::discover_routes()?;
    let routes_json = serde_json::to_string_pretty(&routes_info)?;

    fs::write(&routes_cache_file, routes_json)?;

    println!("✅ Routes cached successfully!");
    println!("   Cache file: {}", routes_cache_file);
    println!("   Total routes: {}", routes_info.len());

    Ok(())
}

pub async fn handle_route_clear_command() -> Result<()> {
    println!("🧹 Clearing route cache...");

    let routes_cache_file = "./storage/framework/cache/routes.cache";

    if Path::new(routes_cache_file).exists() {
        fs::remove_file(routes_cache_file)?;
        println!("✅ Route cache cleared successfully!");
    } else {
        println!("⚠️  Route cache file does not exist.");
    }

    Ok(())
}
