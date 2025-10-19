use anyhow::Result;
use diesel::prelude::*;
use crate::database::DbPool;
use crate::database::seeder::Seeder;
use crate::app::models::oauth::Client;
use crate::app::models::DieselUlid;
use crate::schema::{sys_users, organizations, oauth_clients};

pub struct OAuthClientSeeder;

impl Seeder for OAuthClientSeeder {
    fn class_name(&self) -> &'static str {
        "OAuthClientSeeder"
    }

    fn description(&self) -> Option<&'static str> {
        Some("Seeds OAuth clients for organizations and users with various grant types")
    }

    fn run(&self, pool: &DbPool) -> Result<()> {
        tracing::info!("Running {} seeder", self.class_name());
        println!("🔐 Seeding OAuth clients for organizations and users...");

        // Use a synchronous approach instead of creating a new runtime
        Self::seed_clients_sync(pool)?;

        tracing::info!("{} seeder completed successfully", self.class_name());
        Ok(())
    }
}

impl OAuthClientSeeder {
    fn seed_clients_sync(pool: &DbPool) -> Result<()> {
        let mut conn = pool.get()?;

        // Get system user ID
        let system_user_id: DieselUlid = sys_users::table
            .filter(sys_users::email.eq("system@seeder.internal"))
            .select(sys_users::id)
            .first(&mut conn)?;

        // Get multiple users (first 10 non-system users)
        let users: Vec<(DieselUlid, String, String)> = sys_users::table
            .filter(sys_users::email.not_like("%seeder.internal%"))
            .select((sys_users::id, sys_users::name, sys_users::email))
            .limit(10)
            .load(&mut conn)?;

        // Get organizations (first 15)
        let organizations: Vec<(DieselUlid, String, Option<String>)> = organizations::table
            .select((organizations::id, organizations::name, organizations::code))
            .limit(15)
            .load(&mut conn)?;

        println!("  🔧 Creating OAuth clients...");
        println!("  📊 Found {} users and {} organizations", users.len(), organizations.len());

        // 1. System-level clients (no organization/user association)
        Self::create_system_clients(pool, system_user_id, &mut conn)?;

        // 2. Personal access clients for system
        Self::create_personal_access_clients(pool, system_user_id, &mut conn)?;

        // 3. User-specific clients for multiple users
        let user_count = users.len().min(5); // Create clients for first 5 users
        for (user_id, user_name, user_email) in users.iter().take(user_count) {
            Self::create_user_clients(pool, *user_id, user_name, user_email, &mut conn)?;
        }

        // 4. Organization-specific clients for multiple organizations
        let org_count = organizations.len().min(10); // Create clients for first 10 organizations
        for (org_id, org_name, org_code) in organizations.iter().take(org_count) {
            Self::create_organization_clients(pool, *org_id, org_name, org_code.as_deref(), system_user_id, &mut conn)?;
        }

        // 5. Special purpose clients (SPA, Native, M2M)
        Self::create_special_purpose_clients(pool, system_user_id, &mut conn)?;

        println!("✅ OAuth client seeding complete!");
        println!("  📈 Summary:");
        println!("    - System clients: 4");
        println!("    - Personal access clients: 2");
        println!("    - User-specific clients: {} (for {} users)", user_count * 3, user_count);
        println!("    - Organization clients: {} (for {} organizations)", org_count * 5, org_count);
        println!("    - Special purpose clients: 6");
        println!("    - Total estimated: {}", 4 + 2 + (user_count * 3) + (org_count * 5) + 6);
        Ok(())
    }

    fn create_system_clients(pool: &DbPool, system_user_id: DieselUlid, conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>) -> Result<()> {
        let clients = vec![
            (
                "System Web Application",
                vec!["http://localhost:3000/callback", "http://localhost:8080/callback", "https://app.example.com/callback"],
                false, // not personal
                false, // not password
            ),
            (
                "System Mobile App",
                vec!["myapp://callback", "com.example.app://callback"],
                false,
                false,
            ),
            (
                "System Backend Service",
                vec!["http://localhost:5000/oauth/callback"],
                false,
                false,
            ),
            (
                "System Admin Dashboard",
                vec!["http://localhost:3001/admin/callback"],
                false,
                false,
            ),
        ];

        for (name, redirect_uris, is_personal, is_password) in clients {
            // Check if client exists by name
            let existing: Option<Client> = oauth_clients::table
                .filter(oauth_clients::name.eq(name))
                .first(conn)
                .optional()?;

            if existing.is_none() {
                let redirect_uris_str = redirect_uris.join("\n");
                let client = Client::new(
                    None,  // organization_id
                    Some(system_user_id),  // user_id
                    name.to_string(),
                    None,  // secret will be generated
                    redirect_uris_str,
                    is_personal,
                    is_password,
                    system_user_id,  // created_by_id
                );

                diesel::insert_into(oauth_clients::table)
                    .values((
                        oauth_clients::id.eq(client.id),
                        oauth_clients::organization_id.eq(client.organization_id),
                        oauth_clients::user_id.eq(client.user_id),
                        oauth_clients::name.eq(&client.name),
                        oauth_clients::secret.eq(&client.secret),
                        oauth_clients::provider.eq(&client.provider),
                        oauth_clients::redirect_uris.eq(&client.redirect_uris),
                        oauth_clients::personal_access_client.eq(client.personal_access_client),
                        oauth_clients::password_client.eq(client.password_client),
                        oauth_clients::revoked.eq(client.revoked),
                        oauth_clients::created_at.eq(client.created_at),
                        oauth_clients::updated_at.eq(client.updated_at),
                        oauth_clients::deleted_at.eq(client.deleted_at),
                        oauth_clients::created_by_id.eq(client.created_by_id),
                        oauth_clients::updated_by_id.eq(client.updated_by_id),
                        oauth_clients::deleted_by_id.eq(client.deleted_by_id),
                        oauth_clients::public_key_pem.eq(&client.public_key_pem),
                        oauth_clients::metadata.eq(&client.metadata),
                        oauth_clients::jwks_uri.eq(&client.jwks_uri),
                        oauth_clients::token_endpoint_auth_method.eq(&client.token_endpoint_auth_method),
                        oauth_clients::response_types.eq(&client.response_types),
                        oauth_clients::grant_types.eq(&client.grant_types),
                        oauth_clients::scope.eq(&client.scope),
                        oauth_clients::audience.eq(&client.audience),
                        oauth_clients::require_auth_time.eq(client.require_auth_time),
                        oauth_clients::default_max_age.eq(client.default_max_age),
                        oauth_clients::require_pushed_authorization_requests.eq(client.require_pushed_authorization_requests),
                        oauth_clients::certificate_bound_access_tokens.eq(client.certificate_bound_access_tokens),
                    ))
                    .execute(conn)?;

                println!("    ✓ Created system client: {}", name);
            }
        }

        Ok(())
    }

    fn create_personal_access_clients(_pool: &DbPool, system_user_id: DieselUlid, conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>) -> Result<()> {
        let clients = vec![
            (
                "Personal Access Token Client",
                vec!["http://localhost"],
                true,  // personal access client
                false,
            ),
            (
                "CLI Personal Access Client",
                vec!["http://localhost", "urn:ietf:wg:oauth:2.0:oob"],
                true,  // personal access client
                false,
            ),
        ];

        for (name, redirect_uris, is_personal, is_password) in clients {
            let existing: Option<Client> = oauth_clients::table
                .filter(oauth_clients::name.eq(name))
                .first(conn)
                .optional()?;

            if existing.is_none() {
                let redirect_uris_str = redirect_uris.join("\n");
                let client = Client::new(
                    None,
                    Some(system_user_id),
                    name.to_string(),
                    None,
                    redirect_uris_str,
                    is_personal,
                    is_password,
                    system_user_id,
                );

                diesel::insert_into(oauth_clients::table)
                    .values((
                        oauth_clients::id.eq(client.id),
                        oauth_clients::organization_id.eq(client.organization_id),
                        oauth_clients::user_id.eq(client.user_id),
                        oauth_clients::name.eq(&client.name),
                        oauth_clients::secret.eq(&client.secret),
                        oauth_clients::provider.eq(&client.provider),
                        oauth_clients::redirect_uris.eq(&client.redirect_uris),
                        oauth_clients::personal_access_client.eq(client.personal_access_client),
                        oauth_clients::password_client.eq(client.password_client),
                        oauth_clients::revoked.eq(client.revoked),
                        oauth_clients::created_at.eq(client.created_at),
                        oauth_clients::updated_at.eq(client.updated_at),
                        oauth_clients::deleted_at.eq(client.deleted_at),
                        oauth_clients::created_by_id.eq(client.created_by_id),
                        oauth_clients::updated_by_id.eq(client.updated_by_id),
                        oauth_clients::deleted_by_id.eq(client.deleted_by_id),
                        oauth_clients::public_key_pem.eq(&client.public_key_pem),
                        oauth_clients::metadata.eq(&client.metadata),
                        oauth_clients::jwks_uri.eq(&client.jwks_uri),
                        oauth_clients::token_endpoint_auth_method.eq(&client.token_endpoint_auth_method),
                        oauth_clients::response_types.eq(&client.response_types),
                        oauth_clients::grant_types.eq(&client.grant_types),
                        oauth_clients::scope.eq(&client.scope),
                        oauth_clients::audience.eq(&client.audience),
                        oauth_clients::require_auth_time.eq(client.require_auth_time),
                        oauth_clients::default_max_age.eq(client.default_max_age),
                        oauth_clients::require_pushed_authorization_requests.eq(client.require_pushed_authorization_requests),
                        oauth_clients::certificate_bound_access_tokens.eq(client.certificate_bound_access_tokens),
                    ))
                    .execute(conn)?;

                println!("    ✓ Created personal access client: {}", name);
            }
        }

        Ok(())
    }

    fn create_user_clients(_pool: &DbPool, user_id: DieselUlid, user_name: &str, _user_email: &str, conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>) -> Result<()> {
        let clients: Vec<(String, Vec<String>, bool, bool)> = vec![
            (
                format!("{}'s Personal Dashboard", user_name),
                vec!["http://localhost:3000/user/callback".to_string()],
                false,
                false,
            ),
            (
                format!("{}'s Mobile App", user_name),
                vec![format!("user-{}://callback", user_id.to_string())],
                false,
                false,
            ),
            (
                format!("{}'s Development Tools", user_name),
                vec!["http://localhost:8080/dev/callback".to_string()],
                false,
                false,
            ),
        ];

        for (name, redirect_uris, is_personal, is_password) in clients {
            // Check if client exists by name
            let existing: Option<Client> = oauth_clients::table
                .filter(oauth_clients::name.eq(&name))
                .first(conn)
                .optional()?;

            if existing.is_none() {
                let redirect_uris_str = redirect_uris.join("\n");
                let client = Client::new(
                    None,  // organization_id
                    Some(user_id),  // user_id
                    name,
                    None,  // secret will be generated
                    redirect_uris_str,
                    is_personal,
                    is_password,
                    user_id,  // created_by_id
                );

                diesel::insert_into(oauth_clients::table)
                    .values((
                        oauth_clients::id.eq(client.id),
                        oauth_clients::organization_id.eq(client.organization_id),
                        oauth_clients::user_id.eq(client.user_id),
                        oauth_clients::name.eq(&client.name),
                        oauth_clients::secret.eq(&client.secret),
                        oauth_clients::provider.eq(&client.provider),
                        oauth_clients::redirect_uris.eq(&client.redirect_uris),
                        oauth_clients::personal_access_client.eq(client.personal_access_client),
                        oauth_clients::password_client.eq(client.password_client),
                        oauth_clients::revoked.eq(client.revoked),
                        oauth_clients::created_at.eq(client.created_at),
                        oauth_clients::updated_at.eq(client.updated_at),
                        oauth_clients::deleted_at.eq(client.deleted_at),
                        oauth_clients::created_by_id.eq(client.created_by_id),
                        oauth_clients::updated_by_id.eq(client.updated_by_id),
                        oauth_clients::deleted_by_id.eq(client.deleted_by_id),
                        oauth_clients::public_key_pem.eq(&client.public_key_pem),
                        oauth_clients::metadata.eq(&client.metadata),
                        oauth_clients::jwks_uri.eq(&client.jwks_uri),
                        oauth_clients::token_endpoint_auth_method.eq(&client.token_endpoint_auth_method),
                        oauth_clients::response_types.eq(&client.response_types),
                        oauth_clients::grant_types.eq(&client.grant_types),
                        oauth_clients::scope.eq(&client.scope),
                        oauth_clients::audience.eq(&client.audience),
                        oauth_clients::require_auth_time.eq(client.require_auth_time),
                        oauth_clients::default_max_age.eq(client.default_max_age),
                        oauth_clients::require_pushed_authorization_requests.eq(client.require_pushed_authorization_requests),
                        oauth_clients::certificate_bound_access_tokens.eq(client.certificate_bound_access_tokens),
                    ))
                    .execute(conn)?;

                println!("    ✓ Created user client for: {}", user_name);
            }
        }

        Ok(())
    }

    fn create_organization_clients(_pool: &DbPool, org_id: DieselUlid, org_name: &str, org_code: Option<&str>, system_user_id: DieselUlid, conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>) -> Result<()> {

        let clients = vec![
            (
                format!("{} - Web Portal", org_name),
                vec![
                    format!("https://{}.example.com/oauth/callback", org_code.unwrap_or("org")),
                    format!("http://localhost:3000/org/{}/callback", org_id.to_string()),
                ],
                false,
                false,
            ),
            (
                format!("{} - Mobile Application", org_name),
                vec![
                    format!("org.{}://callback", org_code.unwrap_or("example")),
                ],
                false,
                false,
            ),
            (
                format!("{} - API Integration", org_name),
                vec![
                    format!("https://api.{}.example.com/callback", org_code.unwrap_or("org")),
                ],
                false,
                false,
            ),
            (
                format!("{} - Third-Party Connector", org_name),
                vec![
                    "https://integration.example.com/oauth/callback".to_string(),
                ],
                false,
                false,
            ),
            (
                format!("{} - Internal Tools", org_name),
                vec![
                    format!("http://internal.{}.local/callback", org_code.unwrap_or("org")),
                ],
                false,
                false,
            ),
        ];

        let client_count = clients.len();

        for (name, redirect_uris, is_personal, is_password) in clients {
            // Check if client exists by name
            let existing: Option<Client> = oauth_clients::table
                .filter(oauth_clients::name.eq(&name))
                .first(conn)
                .optional()?;

            if existing.is_none() {
                let redirect_uris_str = redirect_uris.join("\n");
                let client = Client::new(
                    Some(org_id),  // organization_id
                    Some(system_user_id),  // user_id
                    name,
                    None,  // secret will be generated
                    redirect_uris_str,
                    is_personal,
                    is_password,
                    system_user_id,  // created_by_id
                );

                diesel::insert_into(oauth_clients::table)
                    .values((
                        oauth_clients::id.eq(client.id),
                        oauth_clients::organization_id.eq(client.organization_id),
                        oauth_clients::user_id.eq(client.user_id),
                        oauth_clients::name.eq(&client.name),
                        oauth_clients::secret.eq(&client.secret),
                        oauth_clients::provider.eq(&client.provider),
                        oauth_clients::redirect_uris.eq(&client.redirect_uris),
                        oauth_clients::personal_access_client.eq(client.personal_access_client),
                        oauth_clients::password_client.eq(client.password_client),
                        oauth_clients::revoked.eq(client.revoked),
                        oauth_clients::created_at.eq(client.created_at),
                        oauth_clients::updated_at.eq(client.updated_at),
                        oauth_clients::deleted_at.eq(client.deleted_at),
                        oauth_clients::created_by_id.eq(client.created_by_id),
                        oauth_clients::updated_by_id.eq(client.updated_by_id),
                        oauth_clients::deleted_by_id.eq(client.deleted_by_id),
                        oauth_clients::public_key_pem.eq(&client.public_key_pem),
                        oauth_clients::metadata.eq(&client.metadata),
                        oauth_clients::jwks_uri.eq(&client.jwks_uri),
                        oauth_clients::token_endpoint_auth_method.eq(&client.token_endpoint_auth_method),
                        oauth_clients::response_types.eq(&client.response_types),
                        oauth_clients::grant_types.eq(&client.grant_types),
                        oauth_clients::scope.eq(&client.scope),
                        oauth_clients::audience.eq(&client.audience),
                        oauth_clients::require_auth_time.eq(client.require_auth_time),
                        oauth_clients::default_max_age.eq(client.default_max_age),
                        oauth_clients::require_pushed_authorization_requests.eq(client.require_pushed_authorization_requests),
                        oauth_clients::certificate_bound_access_tokens.eq(client.certificate_bound_access_tokens),
                    ))
                    .execute(conn)?;
            }
        }

        println!("    ✓ Created {} clients for organization: {}", client_count, org_name);
        Ok(())
    }

    fn create_special_purpose_clients(_pool: &DbPool, system_user_id: DieselUlid, conn: &mut diesel::r2d2::PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>) -> Result<()> {
        let clients = vec![
            (
                "React SPA Application",
                vec![
                    "http://localhost:3000",
                    "http://localhost:3000/auth/callback",
                    "https://spa.example.com",
                    "https://spa.example.com/auth/callback",
                ],
                false,
                false,
            ),
            (
                "Vue.js SPA Application",
                vec![
                    "http://localhost:8080",
                    "http://localhost:8080/callback",
                    "https://vue-app.example.com/callback",
                ],
                false,
                false,
            ),
            (
                "Mobile iOS App",
                vec![
                    "com.example.app://oauth/callback",
                    "com.example.app.dev://oauth/callback",
                ],
                false,
                false,
            ),
            (
                "Mobile Android App",
                vec![
                    "com.example.android://oauth/callback",
                    "com.example.android.dev://oauth/callback",
                ],
                false,
                false,
            ),
            (
                "Machine-to-Machine Service",
                vec!["https://m2m.example.com/callback"],
                false,
                false,
            ),
            (
                "Microservice API Gateway",
                vec![
                    "http://localhost:9000/oauth/callback",
                    "https://gateway.example.com/oauth/callback",
                ],
                false,
                false,
            ),
        ];

        for (name, redirect_uris, is_personal, is_password) in clients {
            let existing: Option<Client> = oauth_clients::table
                .filter(oauth_clients::name.eq(name))
                .first(conn)
                .optional()?;

            if existing.is_none() {
                let redirect_uris_str = redirect_uris.join("\n");
                let client = Client::new(
                    None,
                    Some(system_user_id),
                    name.to_string(),
                    None,
                    redirect_uris_str,
                    is_personal,
                    is_password,
                    system_user_id,
                );

                diesel::insert_into(oauth_clients::table)
                    .values((
                        oauth_clients::id.eq(client.id),
                        oauth_clients::organization_id.eq(client.organization_id),
                        oauth_clients::user_id.eq(client.user_id),
                        oauth_clients::name.eq(&client.name),
                        oauth_clients::secret.eq(&client.secret),
                        oauth_clients::provider.eq(&client.provider),
                        oauth_clients::redirect_uris.eq(&client.redirect_uris),
                        oauth_clients::personal_access_client.eq(client.personal_access_client),
                        oauth_clients::password_client.eq(client.password_client),
                        oauth_clients::revoked.eq(client.revoked),
                        oauth_clients::created_at.eq(client.created_at),
                        oauth_clients::updated_at.eq(client.updated_at),
                        oauth_clients::deleted_at.eq(client.deleted_at),
                        oauth_clients::created_by_id.eq(client.created_by_id),
                        oauth_clients::updated_by_id.eq(client.updated_by_id),
                        oauth_clients::deleted_by_id.eq(client.deleted_by_id),
                        oauth_clients::public_key_pem.eq(&client.public_key_pem),
                        oauth_clients::metadata.eq(&client.metadata),
                        oauth_clients::jwks_uri.eq(&client.jwks_uri),
                        oauth_clients::token_endpoint_auth_method.eq(&client.token_endpoint_auth_method),
                        oauth_clients::response_types.eq(&client.response_types),
                        oauth_clients::grant_types.eq(&client.grant_types),
                        oauth_clients::scope.eq(&client.scope),
                        oauth_clients::audience.eq(&client.audience),
                        oauth_clients::require_auth_time.eq(client.require_auth_time),
                        oauth_clients::default_max_age.eq(client.default_max_age),
                        oauth_clients::require_pushed_authorization_requests.eq(client.require_pushed_authorization_requests),
                        oauth_clients::certificate_bound_access_tokens.eq(client.certificate_bound_access_tokens),
                    ))
                    .execute(conn)?;

                println!("    ✓ Created special purpose client: {}", name);
            }
        }

        Ok(())
    }
}
