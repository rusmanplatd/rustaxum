use anyhow::Result;
use std::fs;
use std::path::Path;
use chrono::Utc;

pub async fn handle_down_command(message: Option<String>, retry: Option<u64>) -> Result<()> {
    println!("🔒 Putting application into maintenance mode...");

    let storage_dir = "./storage/framework";
    fs::create_dir_all(storage_dir)?;

    let maintenance_file = format!("{}/down", storage_dir);

    let allowed_ips: Vec<String> = vec![];
    let maintenance_data = serde_json::json!({
        "time": Utc::now().timestamp(),
        "message": message.unwrap_or_else(|| "Application is currently undergoing maintenance. Please check back soon.".to_string()),
        "retry": retry.unwrap_or(60),
        "allowed_ips": allowed_ips,
    });

    fs::write(&maintenance_file, serde_json::to_string_pretty(&maintenance_data)?)?;

    println!("✅ Application is now in maintenance mode!");
    println!();
    println!("📝 Maintenance Details:");
    println!("   Message: {}", maintenance_data["message"]);
    println!("   Retry After: {} seconds", maintenance_data["retry"]);
    println!();
    println!("💡 To bring the application back online, run:");
    println!("   cargo run --bin artisan -- up");

    Ok(())
}

pub async fn handle_up_command() -> Result<()> {
    println!("🔓 Bringing application out of maintenance mode...");

    let maintenance_file = "./storage/framework/down";

    if Path::new(maintenance_file).exists() {
        fs::remove_file(maintenance_file)?;
        println!("✅ Application is now live!");
    } else {
        println!("⚠️  Application is not in maintenance mode.");
    }

    Ok(())
}

pub async fn handle_maintenance_status_command() -> Result<()> {
    let maintenance_file = "./storage/framework/down";

    println!("📊 Maintenance Mode Status");
    println!("{}", "=".repeat(60));
    println!();

    if Path::new(maintenance_file).exists() {
        let content = fs::read_to_string(maintenance_file)?;
        let data: serde_json::Value = serde_json::from_str(&content)?;

        println!("🔴 Status: IN MAINTENANCE MODE");
        println!();
        println!("📝 Details:");
        println!("   Message:     {}", data["message"]);
        println!("   Retry After: {} seconds", data["retry"]);

        if let Some(time) = data["time"].as_i64() {
            let datetime = chrono::DateTime::from_timestamp(time, 0)
                .unwrap_or_else(|| Utc::now());
            println!("   Since:       {}", datetime.format("%Y-%m-%d %H:%M:%S UTC"));
        }
    } else {
        println!("🟢 Status: LIVE");
        println!();
        println!("Application is currently running normally.");
    }

    println!();

    Ok(())
}
