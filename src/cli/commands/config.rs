use anyhow::Result;
use std::fs;
use std::path::Path;

pub async fn handle_config_cache_command() -> Result<()> {
    println!("📦 Caching configuration...");

    let config = crate::config::Config::load()?;
    let cache_dir = "./storage/framework/cache";

    fs::create_dir_all(cache_dir)?;

    let config_cache_file = format!("{}/config.cache", cache_dir);

    // Serialize config to JSON for caching
    let config_json = serde_json::to_string_pretty(&serde_json::json!({
        "app": {
            "name": config.app.name,
            "env": config.app.env,
            "debug": config.app.debug,
            "url": config.app.url,
            "port": config.app.port,
        },
        "database": {
            "url": "[REDACTED]", // Don't cache sensitive data
            "pool_max_connections": config.database.pool_max_connections,
            "pool_min_connections": config.database.pool_min_connections,
        },
        "auth": {
            "jwt_expires_in": config.auth.jwt_expires_in,
            "refresh_token_expires_in": config.auth.refresh_token_expires_in,
        },
    }))?;

    fs::write(&config_cache_file, config_json)?;

    println!("✅ Configuration cached successfully!");
    println!("   Cache file: {}", config_cache_file);
    println!("   ⚠️  Sensitive values (database credentials, JWT secrets) are not cached for security.");

    Ok(())
}

pub async fn handle_config_clear_command() -> Result<()> {
    println!("🧹 Clearing configuration cache...");

    let config_cache_file = "./storage/framework/cache/config.cache";

    if Path::new(config_cache_file).exists() {
        fs::remove_file(config_cache_file)?;
        println!("✅ Configuration cache cleared successfully!");
    } else {
        println!("⚠️  Configuration cache file does not exist.");
    }

    Ok(())
}

pub async fn handle_config_show_command() -> Result<()> {
    println!("📋 Application Configuration");
    println!("{}", "=".repeat(60));

    let config = crate::config::Config::load()?;

    println!("\n🔷 Application");
    println!("  Name:        {}", config.app.name);
    println!("  Environment: {}", config.app.env);
    println!("  Debug:       {}", config.app.debug);
    println!("  URL:         {}", config.app.url);
    println!("  Port:        {}", config.app.port);

    println!("\n🔷 Database");
    println!("  Host:        {}", config.database.host);
    println!("  Port:        {}", config.database.port);
    println!("  Database:    {}", config.database.database);
    println!("  Pool Max:    {}", config.database.pool_max_connections);
    println!("  Pool Min:    {}", config.database.pool_min_connections);
    println!("  URL:         [REDACTED for security]");

    println!("\n🔷 JWT/Auth");
    println!("  JWT Expires In:    {} seconds", config.auth.jwt_expires_in);
    println!("  Refresh Expires:   {} seconds", config.auth.refresh_token_expires_in);
    println!("  Min Password Len:  {}", config.auth.password_min_length);
    println!("  Email Verify Req:  {}", config.auth.require_email_verification);
    println!("  Secret:            [REDACTED for security]");

    println!("\n🔷 Cache");
    println!("  Default Store: {}", config.cache.default);
    println!("  Available Stores: {}", config.cache.stores.len());

    println!("\n🔷 Mail");
    println!("  Host: {}", config.mail.host);
    println!("  Port: {}", config.mail.port);
    println!("  From: {}", config.mail.from_address);
    println!("  From Name: {}", config.mail.from_name);

    println!();

    Ok(())
}
