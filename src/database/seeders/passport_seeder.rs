use anyhow::Result;
use crate::database::DbPool;
use crate::database::seeder::Seeder;

pub struct PassportSeeder;

impl Seeder for PassportSeeder {
    fn class_name(&self) -> &'static str {
        "PassportSeeder"
    }

    fn description(&self) -> Option<&'static str> {
        Some("Passport/OAuth2 setup instructions (scopes handled by OAuthScopeSeeder)")
    }

    fn run(&self, pool: &DbPool) -> Result<()> {
        tracing::info!("Running {} seeder", self.class_name());
        println!("🔐 Passport/OAuth2 Setup Guide");
        println!("   ✓ OAuth scopes already seeded by OAuthScopeSeeder");
        println!("   ✓ OAuth clients will be seeded by OAuthClientSeeder");
        println!("   💡 To manually create OAuth clients, run: cargo run --bin artisan -- passport install");
        println!("   💡 To create personal access tokens, run: cargo run --bin artisan -- passport token:create");
        tracing::info!("{} seeder completed successfully", self.class_name());
        Ok(())
    }
}
