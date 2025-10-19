use anyhow::Result;

pub async fn handle_optimize_command() -> Result<()> {
    println!("⚡ Optimizing application...");
    println!();

    // Run all cache commands
    println!("📦 1/3 Caching configuration...");
    crate::cli::commands::config::handle_config_cache_command().await?;

    println!();
    println!("📦 2/3 Caching routes...");
    crate::cli::commands::cache::handle_route_cache_command().await?;

    println!();
    println!("📦 3/3 Caching views...");
    crate::cli::commands::view::handle_view_cache_command().await?;

    println!();
    println!("✅ Application optimized successfully!");
    println!();
    println!("💡 Optimization includes:");
    println!("   • Configuration cached");
    println!("   • Routes cached");
    println!("   • Views cached");
    println!();
    println!("   Run 'cargo run --bin artisan -- optimize:clear' to clear all caches");

    Ok(())
}

pub async fn handle_optimize_clear_command() -> Result<()> {
    println!("🧹 Clearing all cached bootstrap files...");
    println!();

    // Clear all caches
    println!("🧹 1/4 Clearing configuration cache...");
    crate::cli::commands::config::handle_config_clear_command().await?;

    println!();
    println!("🧹 2/4 Clearing route cache...");
    crate::cli::commands::cache::handle_route_clear_command().await?;

    println!();
    println!("🧹 3/4 Clearing view cache...");
    crate::cli::commands::view::handle_view_clear_command().await?;

    println!();
    println!("🧹 4/4 Clearing application cache...");
    crate::cli::commands::cache::handle_cache_clear_command().await?;

    println!();
    println!("✅ All caches cleared successfully!");

    Ok(())
}
