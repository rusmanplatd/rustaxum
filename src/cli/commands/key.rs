use anyhow::Result;
use rand::Rng;
use base64::{Engine as _, engine::general_purpose::STANDARD};

pub async fn handle_key_generate_command(show: bool) -> Result<()> {
    println!("🔑 Generating application encryption key...");

    // Generate 32 random bytes (256 bits)
    let mut rng = rand::thread_rng();
    let key_bytes: Vec<u8> = (0..32).map(|_| rng.gen()).collect();

    // Encode to base64
    let key = STANDARD.encode(&key_bytes);
    let full_key = format!("base64:{}", key);

    println!();
    println!("✅ Application key generated successfully!");
    println!();

    if show {
        println!("🔐 Generated Key:");
        println!("   {}", full_key);
        println!();
    }

    println!("📝 To use this key, add it to your .env file:");
    println!();
    println!("   JWT_SECRET={}", full_key);
    println!();
    println!("⚠️  IMPORTANT:");
    println!("   • Never commit this key to version control");
    println!("   • Store it securely");
    println!("   • Changing this key will invalidate all existing tokens");
    println!();

    if !show {
        println!("💡 Run with --show flag to display the key again");
    }

    Ok(())
}
