use crate::database::DbPool;
use anyhow::Result;
use crate::database::seeder::{Seeder, SeederContext};
use crate::database::seeders::{
    user_seeder::UserSeeder,
    role_permission_seeder::RolePermissionSeeder,
    OAuthScopeSeeder,
    PassportSeeder,
    OAuthClientSeeder,
    country_seeder::Countryseeder,
    province_seeder::Provinceseeder,
    city_seeder::Cityseeder,
    district_seeder::Districtseeder,
    village_seeder::Villageseeder,
    OrganizationDomainSeeder,
    OrganizationTypeSeeder,
    organization_seeder::OrganizationSeeder,
    OrganizationPositionLevelSeeder,
    OrganizationPositionSeeder,
    UserOrganizationSeeder,
};

pub struct DatabaseSeeder;

impl Seeder for DatabaseSeeder {
    fn class_name(&self) -> &'static str {
        "DatabaseSeeder"
    }

    fn description(&self) -> Option<&'static str> {
        Some("Run all seeders including geographic data, users, RBAC, and ABAC")
    }

    fn run(&self, pool: &DbPool) -> Result<()> {
        let context = SeederContext::new(pool);

        println!("🌱 Database Seeding Started");
        println!("───────────────────────────");

        // User management
        context.call(UserSeeder)?;
        // Authorization systems
        context.call(RolePermissionSeeder)?;
        // OAuth2 scopes and clients
        context.call(OAuthScopeSeeder)?;
        context.call(PassportSeeder)?;

        // Geographic data seeders
        context.call(Countryseeder)?;
        context.call(Provinceseeder)?;
        context.call(Cityseeder)?;
        context.call(Districtseeder)?;
        context.call(Villageseeder)?;

        // Organization and position structure
        context.call(OrganizationDomainSeeder)?;
        context.call(OrganizationTypeSeeder)?;
        context.call(OrganizationSeeder)?;
        context.call(OrganizationPositionLevelSeeder)?;
        context.call(OrganizationPositionSeeder)?;
        context.call(UserOrganizationSeeder)?;

        // OAuth clients for organizations and users (must run after organizations)
        context.call(OAuthClientSeeder)?;

        println!("───────────────────────────");
        println!("✅ Database seeding completed successfully!");
        Ok(())
    }
}
