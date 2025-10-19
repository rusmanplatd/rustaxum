use anyhow::Result;
use std::fs;
use std::path::Path;

pub async fn handle_view_cache_command() -> Result<()> {
    println!("📦 Compiling view templates...");

    let views_dir = "./resources/views";
    let cache_dir = "./storage/framework/views";

    // Create cache directory
    fs::create_dir_all(cache_dir)?;

    if !Path::new(views_dir).exists() {
        println!("⚠️  Views directory does not exist: {}", views_dir);
        println!("   Creating directory...");
        fs::create_dir_all(views_dir)?;
        println!("✅ Views directory created!");
        return Ok(());
    }

    // Find and compile all template files
    let mut compiled_count = 0;

    fn compile_views_recursive(dir: &Path, cache_dir: &str, count: &mut usize) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                compile_views_recursive(&path, cache_dir, count)?;
            } else if path.is_file() {
                // Check for template files (.hbs, .html, etc.)
                if let Some(ext) = path.extension() {
                    if ext == "hbs" || ext == "html" || ext == "handlebars" {
                        // Read template content
                        let content = fs::read_to_string(&path)?;

                        // Create cache filename
                        let cache_filename = path
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("unknown");

                        let cache_path = format!("{}/{}.cache", cache_dir, cache_filename);

                        // Write compiled template (in production, this would be pre-compiled)
                        fs::write(&cache_path, content)?;

                        *count += 1;
                        println!("   ✓ Compiled: {}", path.display());
                    }
                }
            }
        }
        Ok(())
    }

    compile_views_recursive(Path::new(views_dir), cache_dir, &mut compiled_count)?;

    println!();
    println!("✅ Views cached successfully!");
    println!("   Total templates compiled: {}", compiled_count);
    println!("   Cache directory: {}", cache_dir);

    Ok(())
}

pub async fn handle_view_clear_command() -> Result<()> {
    println!("🧹 Clearing compiled views...");

    let cache_dir = "./storage/framework/views";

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

        println!("✅ View cache cleared successfully! ({} files removed)", count);
    } else {
        println!("⚠️  View cache directory does not exist.");
    }

    Ok(())
}

pub async fn handle_view_list_command() -> Result<()> {
    println!("📋 Available View Templates");
    println!("{}", "=".repeat(60));
    println!();

    let views_dir = "./resources/views";

    if !Path::new(views_dir).exists() {
        println!("⚠️  Views directory does not exist: {}", views_dir);
        return Ok(());
    }

    let mut count = 0;

    fn list_views_recursive(dir: &Path, indent: usize, count: &mut usize) -> Result<()> {
        let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|e| e.path());

        for entry in entries {
            let path = entry.path();
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("unknown");

            if path.is_dir() {
                println!("{}📁 {}/", "  ".repeat(indent), name);
                list_views_recursive(&path, indent + 1, count)?;
            } else if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "hbs" || ext == "html" || ext == "handlebars" {
                        println!("{}📄 {}", "  ".repeat(indent), name);
                        *count += 1;
                    }
                }
            }
        }
        Ok(())
    }

    list_views_recursive(Path::new(views_dir), 0, &mut count)?;

    println!();
    println!("Total templates: {}", count);

    Ok(())
}
