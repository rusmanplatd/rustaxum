use anyhow::Result;
use crate::database::DbPool;
use ulid::Ulid;
use diesel::prelude::*;
use chrono::{Utc, Duration};

use crate::cli::PassportCommands;
use crate::app::services::oauth::{ClientService, ScopeService, TokenService};
use crate::app::models::oauth::{CreateClient, CreateScope, AccessToken, RefreshToken};
use crate::app::models::DieselUlid;
use crate::app::models::user::User;
use crate::schema::{oauth_access_tokens, oauth_refresh_tokens, sys_users, oauth_clients};

pub async fn handle_passport_command(cmd: PassportCommands) -> Result<()> {
    let config = crate::config::Config::load()?;
    let pool = crate::database::create_pool(&config)?;

    match cmd {
        PassportCommands::Install => handle_install(&pool).await,
        PassportCommands::CreateClient { name, redirect_uris, personal, password } => {
            handle_create_client(&pool, name, redirect_uris, personal, password).await
        },
        PassportCommands::ListClients => handle_list_clients(&pool).await,
        PassportCommands::RevokeClient { client_id } => handle_revoke_client(&pool, client_id).await,
        PassportCommands::DeleteClient { client_id } => handle_delete_client(&pool, client_id).await,
        PassportCommands::RegenerateSecret { client_id } => handle_regenerate_secret(&pool, client_id).await,
        PassportCommands::CreateScope { name, description, default } => {
            handle_create_scope(&pool, name, description, default).await
        },
        PassportCommands::ListScopes => handle_list_scopes(&pool).await,
        PassportCommands::DeleteScope { scope } => handle_delete_scope(&pool, scope).await,
        PassportCommands::ListTokens { user_id } => handle_list_tokens(&pool, user_id).await,
        PassportCommands::RevokeToken { token_id } => handle_revoke_token(&pool, token_id).await,
        PassportCommands::RevokeAllUserTokens { user_id } => handle_revoke_all_user_tokens(&pool, user_id).await,
        PassportCommands::CreateToken { user_id, name, scopes, expires_in } => {
            handle_create_token(&pool, user_id, name, scopes, expires_in).await
        },
        PassportCommands::InspectToken { token_id } => handle_inspect_token(&pool, token_id).await,
        PassportCommands::ListRefreshTokens { user_id } => handle_list_refresh_tokens(&pool, user_id).await,
        PassportCommands::RevokeRefreshToken { token_id } => handle_revoke_refresh_token(&pool, token_id).await,
        PassportCommands::RevokeAllUserRefreshTokens { user_id } => handle_revoke_all_user_refresh_tokens(&pool, user_id).await,
        PassportCommands::AttachScopes { client_id, scopes } => handle_attach_scopes(&pool, client_id, scopes).await,
        PassportCommands::DetachScopes { client_id, scopes } => handle_detach_scopes(&pool, client_id, scopes).await,
    }
}

async fn handle_install(pool: &DbPool) -> Result<()> {
    use diesel::prelude::*;
    use crate::schema::{oauth_clients, oauth_scopes, sys_users};

    println!("📦 Installing OAuth2/Passport...");
    
    // Get system user ID
    let mut conn = pool.get()?;
    let system_user_id = sys_users::table
        .filter(sys_users::email.eq("system@seeder.internal"))
        .select(sys_users::id)
        .first::<String>(&mut conn)?;

    // Check if tables already exist by trying to count records
    let mut conn = pool.get()?;
    let client_count = oauth_clients::table.count().get_result::<i64>(&mut conn);

    match client_count {
        Ok(_) => {
            println!("✅ OAuth2 tables already exist!");
        },
        Err(_) => {
            println!("❌ OAuth2 tables do not exist. Please run migrations first:");
            println!("   cargo run --bin artisan migrate");
            return Ok(());
        }
    }

    // Create default personal access client if none exists
    match ClientService::find_personal_access_client(pool)? {
        Some(_) => {
            println!("✅ Personal access client already exists!");
        },
        None => {
            // Parse the system user ID string into a ULID
            let system_user_ulid = Ulid::from_string(&system_user_id).expect("Invalid system user ID format");
            let diesel_user_id = crate::app::models::diesel_ulid::DieselUlid(system_user_ulid);

            let create_client = CreateClient {
                organization_id: None,
                user_id: Some(diesel_user_id),
                name: "Personal Access Client".to_string(),
                redirect_uris: vec!["http://localhost".to_string()],
                personal_access_client: true,
                password_client: false,
            };

            let client = ClientService::create_client(pool, create_client, Some(&system_user_id)).await?;
            println!("✅ Created personal access client: {}", client.id);
        }
    }

    // Check if default scopes exist
    let scope_count = oauth_scopes::table.count().get_result::<i64>(&mut conn)?;

    if scope_count == 0 {
        println!("⚠️  No scopes found. Default scopes should be created via migrations.");
        println!("   Please ensure migration 008_create_oauth_scopes_table.sql has been run.");
    } else {
        println!("✅ Found {} existing scopes", scope_count);
    }

    println!("\n🎉 OAuth2/Passport installation complete!");
    println!("\nYou can now:");
    println!("  • Create OAuth2 clients with: cargo run --bin artisan passport client --name 'My App' --redirect-uris 'http://localhost:3000/callback'");
    println!("  • Create personal access tokens programmatically");
    println!("  • Use OAuth2 authorization code flow");
    println!("  • Protect routes with scope-based middleware");

    Ok(())
}

async fn handle_create_client(pool: &DbPool, name: String, redirect_uris: String, personal: bool, password: bool) -> Result<()> {
    println!("🔧 Creating OAuth2 client...");

    let redirect_uri_list: Vec<String> = redirect_uris
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    let create_client = CreateClient {
        organization_id: None,
        user_id: None, // System client
        name: name.clone(),
        redirect_uris: redirect_uri_list,
        personal_access_client: personal,
        password_client: password,
    };

    let client = ClientService::create_client(pool, create_client, None).await?;

    println!("✅ Client created successfully!");
    println!("   Client ID: {}", client.id);
    println!("   Client Name: {}", client.name);

    if let Some(secret) = &client.secret {
        println!("   Client Secret: {}", secret);
        println!("   ⚠️  Store the secret securely - it won't be shown again!");
    }

    println!("   Personal Access Client: {}", client.personal_access_client);
    println!("   Password Client: {}", client.password_client);
    println!("   Redirect URIs: {}", client.redirect_uris.join(", "));

    Ok(())
}

async fn handle_list_clients(pool: &DbPool) -> Result<()> {
    println!("📋 Listing OAuth2 clients...");

    let clients = ClientService::list_clients(pool, None)?;

    if clients.is_empty() {
        println!("No OAuth2 clients found.");
        return Ok(());
    }

    println!("\n{:<26} {:<30} {:<8} {:<8} {:<8}", "ID", "Name", "Personal", "Password", "Revoked");
    println!("{}", "-".repeat(90));

    for client in clients {
        println!(
            "{:<26} {:<30} {:<8} {:<8} {:<8}",
            client.id,
            if client.name.len() > 28 { format!("{}...", &client.name[..25]) } else { client.name },
            client.personal_access_client,
            client.password_client,
            client.revoked
        );
    }

    Ok(())
}

async fn handle_revoke_client(pool: &DbPool, client_id: String) -> Result<()> {
    println!("🔒 Revoking OAuth2 client...");

    ClientService::revoke_client(pool, client_id.clone())?;

    println!("✅ Client {} has been revoked!", client_id);
    println!("   All associated access tokens have also been revoked.");

    Ok(())
}

async fn handle_delete_client(pool: &DbPool, client_id: String) -> Result<()> {
    println!("🗑️  Deleting OAuth2 client...");

    // Check if client exists first
    let client = ClientService::find_by_id(pool, client_id.clone())?;
    match client {
        Some(client) => {
            println!("   Found client: {}", client.name);
        },
        None => {
            println!("❌ Client not found: {}", client_id);
            return Ok(());
        }
    }

    ClientService::delete_client(pool, client_id.clone())?;

    println!("✅ Client {} has been deleted!", client_id);
    println!("   ⚠️  This action cannot be undone!");

    Ok(())
}

async fn handle_regenerate_secret(pool: &DbPool, client_id: String) -> Result<()> {
    println!("🔄 Regenerating client secret...");

    let new_secret = ClientService::regenerate_secret(pool, client_id.clone())?;

    println!("✅ New client secret generated!");
    println!("   Client ID: {}", client_id);
    println!("   New Secret: {}", new_secret);
    println!("   ⚠️  Store the secret securely - it won't be shown again!");
    println!("   ⚠️  Update your application configuration with the new secret!");

    Ok(())
}

async fn handle_create_scope(pool: &DbPool, name: String, description: Option<String>, default: bool) -> Result<()> {
    println!("🏷️  Creating OAuth2 scope...");

    let create_scope = CreateScope {
        name: name.clone(),
        description,
        is_default: default,
    };

    let scope = ScopeService::create_scope(pool, create_scope)?;

    println!("✅ Scope created successfully!");
    println!("   Name: {}", scope.name);

    if let Some(desc) = &scope.description {
        println!("   Description: {}", desc);
    }

    println!("   Default: {}", scope.is_default);

    Ok(())
}

async fn handle_list_scopes(pool: &DbPool) -> Result<()> {
    println!("📋 Listing OAuth2 scopes...");

    let scopes = ScopeService::list_scopes(pool)?;

    if scopes.is_empty() {
        println!("No OAuth2 scopes found.");
        return Ok(());
    }

    println!("\n{:<26} {:<20} {:<50} {:<8}", "ID", "Name", "Description", "Default");
    println!("{}", "-".repeat(110));

    for scope in scopes {
        let description = scope.description
            .as_deref()
            .map(|d| if d.len() > 47 { format!("{}...", &d[..44]) } else { d.to_string() })
            .unwrap_or_else(|| "-".to_string());

        println!(
            "{:<26} {:<20} {:<50} {:<8}",
            scope.id,
            scope.name,
            description,
            scope.is_default
        );
    }

    Ok(())
}

async fn handle_delete_scope(pool: &DbPool, scope: String) -> Result<()> {
    println!("🗑️  Deleting OAuth2 scope...");

    // Try to parse as ULID first, then fallback to name lookup
    let scope_id = match Ulid::from_string(&scope) {
        Ok(id) => id,
        Err(_) => {
            // Look up by name
            match ScopeService::find_by_name(pool, &scope)? {
                Some(found_scope) => found_scope.id.inner(),
                None => {
                    println!("❌ Scope not found: {}", scope);
                    return Ok(());
                }
            }
        }
    };

    ScopeService::delete_scope(pool, scope_id.to_string())?;

    println!("✅ Scope {} has been deleted!", scope);
    println!("   ⚠️  This action cannot be undone!");

    Ok(())
}

async fn handle_list_tokens(pool: &DbPool, user_id: Option<String>) -> Result<()> {
    println!("📋 Listing access tokens...");

    let tokens = match user_id {
        Some(uid) => {
            TokenService::list_user_tokens(pool, uid).await?
        },
        None => {
            // List all tokens (this would need a new method in TokenService)
            println!("❌ Listing all tokens is not implemented yet. Please specify --user-id");
            return Ok(());
        }
    };

    if tokens.is_empty() {
        println!("No access tokens found.");
        return Ok(());
    }

    println!("\n{:<26} {:<26} {:<30} {:<8} {:<20}", "Token ID", "User ID", "Name", "Revoked", "Expires At");
    println!("{}", "-".repeat(120));

    for token in tokens {
        let token_response = token.to_response();
        let expires_str = token_response.expires_at
            .map(|exp| exp.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "Never".to_string());

        let name = token_response.name
            .as_deref()
            .unwrap_or("-");

        println!(
            "{:<26} {:<26} {:<30} {:<8} {:<20}",
            token_response.id,
            token_response.user_id.as_deref().unwrap_or("-"),
            if name.len() > 28 { format!("{}...", &name[..25]) } else { name.to_string() },
            token_response.revoked,
            expires_str
        );
    }

    Ok(())
}

async fn handle_revoke_token(pool: &DbPool, token_id: String) -> Result<()> {
    println!("🔒 Revoking access token...");

    TokenService::revoke_access_token(pool, token_id.clone())?;

    println!("✅ Token {} has been revoked!", token_id);

    Ok(())
}

async fn handle_revoke_all_user_tokens(pool: &DbPool, user_id: String) -> Result<()> {
    println!("🔒 Revoking all tokens for user...");

    TokenService::revoke_all_user_tokens(pool, user_id.clone())?;

    println!("✅ All tokens for user {} have been revoked!", user_id);

    Ok(())
}

async fn handle_create_token(pool: &DbPool, user_id: String, name: String, scopes: String, expires_in: Option<i64>) -> Result<()> {
    println!("🔑 Creating personal access token...");

    let mut conn = pool.get()?;

    // Find the user
    let user = sys_users::table
        .filter(sys_users::id.eq(&user_id))
        .select(User::as_select())
        .first(&mut conn)?;

    // Find personal access client
    let personal_client = ClientService::find_personal_access_client(pool)?
        .ok_or_else(|| anyhow::anyhow!("No personal access client found. Run 'passport install' first."))?;

    // Parse scopes
    let scope_list: Vec<String> = scopes
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    // Create the token
    let expires_at = match expires_in {
        Some(seconds) => Some(Utc::now() + Duration::seconds(seconds)),
        None => Some(Utc::now() + Duration::days(365)), // Default to 1 year
    };

    // Join scopes as comma-separated string
    let scopes_str = Some(scope_list.join(","));

    let token = AccessToken {
        id: DieselUlid::new(),
        client_id: personal_client.id.to_string(),
        user_id: Some(user.id.to_string()),
        name: Some(name.clone()),
        scopes: scopes_str,
        revoked: false,
        expires_at,
        created_at: Utc::now(),
        updated_at: Utc::now(),
        jwk_thumbprint: None,
    };

    diesel::insert_into(oauth_access_tokens::table)
        .values(&token)
        .execute(&mut conn)?;

    // Generate JWT
    let jwt_token = TokenService::generate_jwt_token(pool, &token, &personal_client.id.to_string())?;

    println!("✅ Personal access token created successfully!");
    println!("   Token ID: {}", token.id.to_string());
    println!("   User: {} ({})", user.name, user.email);
    println!("   Name: {}", name);
    println!("   Scopes: {}", scope_list.join(", "));
    println!("   Expires: {}", expires_at.map(|e| e.to_rfc3339()).unwrap_or_else(|| "Never".to_string()));
    println!("\n   JWT Token:");
    println!("   {}", jwt_token);
    println!("\n   ⚠️  Store this token securely - it won't be shown again!");

    Ok(())
}

async fn handle_inspect_token(pool: &DbPool, token_id: String) -> Result<()> {
    println!("🔍 Inspecting access token...");

    let mut conn = pool.get()?;

    // Parse token ID
    let ulid = Ulid::from_string(&token_id)?;
    let diesel_ulid = DieselUlid(ulid);

    // Find token
    let token: AccessToken = oauth_access_tokens::table
        .filter(oauth_access_tokens::id.eq(diesel_ulid))
        .first(&mut conn)?;

    // Find client
    let client_ulid = Ulid::from_string(&token.client_id)?;
    let diesel_client_id = DieselUlid(client_ulid);
    let client = oauth_clients::table
        .filter(oauth_clients::id.eq(diesel_client_id))
        .first::<crate::app::models::oauth::Client>(&mut conn)
        .optional()?;

    // Find user if exists
    let user: Option<(String, String)> = if let Some(uid) = &token.user_id {
        let user_ulid = Ulid::from_string(uid)?;
        let diesel_user_id = DieselUlid(user_ulid);
        sys_users::table
            .filter(sys_users::id.eq(diesel_user_id))
            .select((sys_users::name, sys_users::email))
            .first(&mut conn)
            .optional()?
    } else {
        None
    };

    println!("\n{:━<80}", "");
    println!("Token Details");
    println!("{:━<80}", "");
    println!("   Token ID: {}", token.id.to_string());
    println!("   Client ID: {}", token.client_id);

    if let Some(c) = client {
        println!("   Client Name: {}", c.name);
        println!("   Personal Access Client: {}", c.personal_access_client);
    }

    if let Some((name, email)) = user {
        println!("   User: {} ({})", name, email);
    }

    if let Some(n) = &token.name {
        println!("   Token Name: {}", n);
    }

    println!("   Scopes: {}", token.scopes.as_deref().unwrap_or("none"));
    println!("   Revoked: {}", token.revoked);
    println!("   Expired: {}", token.is_expired());
    println!("   Valid: {}", token.is_valid());
    println!("   Created At: {}", token.created_at.to_rfc3339());
    println!("   Updated At: {}", token.updated_at.to_rfc3339());

    if let Some(exp) = token.expires_at {
        println!("   Expires At: {}", exp.to_rfc3339());
        let remaining = exp - Utc::now();
        if remaining.num_seconds() > 0 {
            println!("   Time Remaining: {} days, {} hours", remaining.num_days(), remaining.num_hours() % 24);
        }
    } else {
        println!("   Expires At: Never");
    }

    println!("{:━<80}", "");

    Ok(())
}

async fn handle_list_refresh_tokens(pool: &DbPool, user_id: Option<String>) -> Result<()> {
    println!("📋 Listing refresh tokens...");

    let mut conn = pool.get()?;

    let tokens: Vec<RefreshToken> = match user_id {
        Some(uid) => {
            // Join with access_tokens to filter by user_id
            oauth_refresh_tokens::table
                .inner_join(oauth_access_tokens::table.on(
                    oauth_refresh_tokens::access_token_id.eq(oauth_access_tokens::id.nullable().assume_not_null())
                ))
                .filter(oauth_access_tokens::user_id.eq(uid))
                .select((
                    oauth_refresh_tokens::id,
                    oauth_refresh_tokens::access_token_id,
                    oauth_refresh_tokens::revoked,
                    oauth_refresh_tokens::expires_at,
                    oauth_refresh_tokens::created_at,
                    oauth_refresh_tokens::updated_at,
                ))
                .load(&mut conn)?
        },
        None => {
            oauth_refresh_tokens::table
                .select((
                    oauth_refresh_tokens::id,
                    oauth_refresh_tokens::access_token_id,
                    oauth_refresh_tokens::revoked,
                    oauth_refresh_tokens::expires_at,
                    oauth_refresh_tokens::created_at,
                    oauth_refresh_tokens::updated_at,
                ))
                .load(&mut conn)?
        }
    };

    if tokens.is_empty() {
        println!("No refresh tokens found.");
        return Ok(());
    }

    println!("\n{:<26} {:<26} {:<8} {:<8} {:<20}", "Token ID", "Access Token ID", "Revoked", "Expired", "Expires At");
    println!("{}", "-".repeat(120));

    for token in tokens {
        let expires_str = token.expires_at
            .map(|exp| exp.format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| "Never".to_string());

        println!(
            "{:<26} {:<26} {:<8} {:<8} {:<20}",
            token.id.to_string(),
            token.access_token_id,
            token.revoked,
            token.is_expired(),
            expires_str
        );
    }

    Ok(())
}

async fn handle_revoke_refresh_token(pool: &DbPool, token_id: String) -> Result<()> {
    println!("🔒 Revoking refresh token...");

    let mut conn = pool.get()?;

    let ulid = Ulid::from_string(&token_id)?;
    let diesel_ulid = DieselUlid(ulid);

    diesel::update(oauth_refresh_tokens::table)
        .filter(oauth_refresh_tokens::id.eq(diesel_ulid))
        .set((
            oauth_refresh_tokens::revoked.eq(true),
            oauth_refresh_tokens::updated_at.eq(Utc::now()),
        ))
        .execute(&mut conn)?;

    println!("✅ Refresh token {} has been revoked!", token_id);

    Ok(())
}

async fn handle_revoke_all_user_refresh_tokens(pool: &DbPool, user_id: String) -> Result<()> {
    println!("🔒 Revoking all refresh tokens for user...");

    let mut conn = pool.get()?;

    // Find all access tokens for the user
    let access_token_ids: Vec<String> = oauth_access_tokens::table
        .filter(oauth_access_tokens::user_id.eq(&user_id))
        .select(oauth_access_tokens::id)
        .load::<DieselUlid>(&mut conn)?
        .into_iter()
        .map(|id| id.to_string())
        .collect();

    if access_token_ids.is_empty() {
        println!("No access tokens found for user {}", user_id);
        return Ok(());
    }

    // Revoke all refresh tokens associated with those access tokens
    let count = diesel::update(oauth_refresh_tokens::table)
        .filter(oauth_refresh_tokens::access_token_id.eq_any(&access_token_ids))
        .set((
            oauth_refresh_tokens::revoked.eq(true),
            oauth_refresh_tokens::updated_at.eq(Utc::now()),
        ))
        .execute(&mut conn)?;

    println!("✅ Revoked {} refresh tokens for user {}!", count, user_id);

    Ok(())
}

async fn handle_attach_scopes(pool: &DbPool, client_id: String, scopes: String) -> Result<()> {
    println!("🏷️  Attaching scopes to client...");

    let mut conn = pool.get()?;

    // Parse client ID to DieselUlid
    let ulid = Ulid::from_string(&client_id)?;
    let diesel_client_id = DieselUlid(ulid);

    // Find client
    let mut client = oauth_clients::table
        .filter(oauth_clients::id.eq(diesel_client_id))
        .select(crate::app::models::oauth::Client::as_select())
        .first(&mut conn)?;

    // Parse new scopes
    let new_scopes: Vec<String> = scopes
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    // Validate scopes exist
    use crate::schema::oauth_scopes;
    for scope in &new_scopes {
        let exists = oauth_scopes::table
            .filter(oauth_scopes::name.eq(scope))
            .count()
            .get_result::<i64>(&mut conn)?;

        if exists == 0 {
            println!("⚠️  Warning: Scope '{}' does not exist in the database", scope);
        }
    }

    // Parse existing scopes (space-separated per OAuth 2.1 spec)
    let mut existing_scopes: Vec<String> = client.scope
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    // Merge with new scopes (avoid duplicates)
    for scope in new_scopes {
        if !existing_scopes.contains(&scope) {
            existing_scopes.push(scope);
        }
    }

    // Join back as space-separated string
    let updated_scope = existing_scopes.join(" ");

    // Update client
    diesel::update(oauth_clients::table)
        .filter(oauth_clients::id.eq(diesel_client_id))
        .set((
            oauth_clients::scope.eq(&updated_scope),
            oauth_clients::updated_at.eq(Utc::now()),
        ))
        .execute(&mut conn)?;

    println!("✅ Scopes attached successfully!");
    println!("   Client: {}", client.name);
    println!("   Current scopes: {}", updated_scope);

    Ok(())
}

async fn handle_detach_scopes(pool: &DbPool, client_id: String, scopes: String) -> Result<()> {
    println!("🗑️  Detaching scopes from client...");

    let mut conn = pool.get()?;

    // Parse client ID to DieselUlid
    let ulid = Ulid::from_string(&client_id)?;
    let diesel_client_id = DieselUlid(ulid);

    // Find client
    let client = oauth_clients::table
        .filter(oauth_clients::id.eq(diesel_client_id))
        .select(crate::app::models::oauth::Client::as_select())
        .first(&mut conn)?;

    // Parse scopes to remove
    let remove_scopes: Vec<String> = scopes
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    // Parse existing scopes (space-separated per OAuth 2.1 spec)
    let mut existing_scopes: Vec<String> = client.scope
        .split_whitespace()
        .map(|s| s.to_string())
        .collect();

    // Remove scopes
    existing_scopes.retain(|s| !remove_scopes.contains(s));

    // Join back as space-separated string
    let updated_scope = existing_scopes.join(" ");

    // Update client
    diesel::update(oauth_clients::table)
        .filter(oauth_clients::id.eq(diesel_client_id))
        .set((
            oauth_clients::scope.eq(&updated_scope),
            oauth_clients::updated_at.eq(Utc::now()),
        ))
        .execute(&mut conn)?;

    println!("✅ Scopes detached successfully!");
    println!("   Client: {}", client.name);
    println!("   Current scopes: {}", updated_scope);

    Ok(())
}
