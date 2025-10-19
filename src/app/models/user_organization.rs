use super::DieselUlid;
use serde::{Deserialize, Serialize};
use diesel::prelude::*;
use crate::database::DbPool;
use chrono::{DateTime, Utc};
use anyhow::Result;
use ulid::Ulid;
use std::collections::HashMap;
use serde_json::{json, Value};
use utoipa::ToSchema;
use crate::app::query_builder::{SortDirection};
use crate::app::models::{HasModelType, HasRoles};
use crate::schema::{user_organizations, sys_roles, sys_model_has_roles, sys_permissions, sys_model_has_permissions};

#[derive(QueryableByName)]
struct CountResult {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    count: i64,
}

/// User organization model representing the relationship between users and organizations
/// Contains employment information, organization position, and temporal data
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Queryable, Identifiable, Selectable, Insertable)]
#[diesel(table_name = user_organizations)]
pub struct UserOrganization {
    /// Unique identifier for the user-organization relationship
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub id: DieselUlid,
    /// ID of the user in this relationship
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub user_id: DieselUlid,
    /// ID of the organization in this relationship
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub organization_id: DieselUlid,
    /// ID of the organization position held by the user
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub organization_position_id: DieselUlid,
    /// Whether this employment relationship is currently active
    #[schema(example = true)]
    pub is_active: bool,
    /// When the employment started
    #[schema(example = "2023-01-01T00:00:00Z")]
    pub started_at: DateTime<Utc>,
    /// When the employment ended (if applicable)
    #[schema(example = "2024-01-01T00:00:00Z")]
    pub ended_at: Option<DateTime<Utc>>,
    /// Creation timestamp
    #[schema(example = "2023-01-01T00:00:00Z")]
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    #[schema(example = "2023-01-01T00:00:00Z")]
    pub updated_at: DateTime<Utc>,
    /// Soft delete timestamp
    pub deleted_at: Option<DateTime<Utc>>,
    /// User who created this relationship
    pub created_by_id: DieselUlid,
    /// User who last updated this relationship
    pub updated_by_id: DieselUlid,
    /// User who deleted this relationship
    pub deleted_by_id: Option<DieselUlid>,
}

/// Create user organization payload for service layer
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateUserOrganization {
    pub user_id: DieselUlid,
    pub organization_id: DieselUlid,
    pub organization_position_id: DieselUlid,
    pub started_at: Option<DateTime<Utc>>,
}

/// Update user organization payload for service layer
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateUserOrganization {
    pub organization_id: Option<DieselUlid>,
    pub organization_position_id: Option<DieselUlid>,
    pub is_active: Option<bool>,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<Option<DateTime<Utc>>>,
}

/// User organization response payload for API endpoints
#[derive(Debug, Serialize, ToSchema)]
pub struct UserOrganizationResponse {
    pub id: DieselUlid,
    pub user_id: DieselUlid,
    pub organization_id: DieselUlid,
    pub organization_position_id: DieselUlid,
    pub is_active: bool,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by_id: DieselUlid,
    pub updated_by_id: DieselUlid,
    pub deleted_by_id: Option<DieselUlid>,
}


impl UserOrganization {
    pub fn new(user_id: String, organization_id: String, organization_position_id: String, started_at: Option<DateTime<Utc>>, created_by_id: String, updated_by_id: String) -> Self {
        let now = Utc::now();
        UserOrganization {
            id: DieselUlid::new(),
            user_id: DieselUlid(Ulid::from_string(&user_id).unwrap()),
            organization_id: DieselUlid(Ulid::from_string(&organization_id).unwrap()),
            organization_position_id: DieselUlid(Ulid::from_string(&organization_position_id).unwrap()),
            is_active: true,
            started_at: started_at.unwrap_or(now),
            ended_at: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            created_by_id: DieselUlid(Ulid::from_string(&created_by_id).unwrap()),
            updated_by_id: DieselUlid(Ulid::from_string(&updated_by_id).unwrap()),
            deleted_by_id: None,
        }
    }

    pub fn to_response(&self) -> UserOrganizationResponse {
        UserOrganizationResponse {
            id: self.id,
            user_id: self.user_id.clone(),
            organization_id: self.organization_id.clone(),
            organization_position_id: self.organization_position_id.clone(),
            is_active: self.is_active,
            started_at: self.started_at,
            ended_at: self.ended_at,
            created_at: self.created_at,
            updated_at: self.updated_at,
            deleted_at: self.deleted_at,
            created_by_id: self.created_by_id,
            updated_by_id: self.updated_by_id,
            deleted_by_id: self.deleted_by_id,
        }
    }

    // RBAC Methods for UserOrganization

    /// Check if user has a specific role in an organization
    pub fn user_has_role_in_organization(
        pool: &DbPool,
        user_id: String,
        organization_id: String,
        role_name: &str,
    ) -> Result<bool> {
        let mut conn = pool.get()?;

        let count = user_organizations::table
            .inner_join(sys_model_has_roles::table.on(
                sys_model_has_roles::model_id.eq(user_organizations::id)
                    .and(sys_model_has_roles::model_type.eq("UserOrganization"))
            ))
            .inner_join(sys_roles::table.on(sys_roles::id.eq(sys_model_has_roles::role_id)))
            .filter(user_organizations::user_id.eq(user_id))
            .filter(user_organizations::organization_id.eq(organization_id))
            .filter(sys_roles::name.eq(role_name))
            .filter(user_organizations::is_active.eq(true))
            .count()
            .get_result::<i64>(&mut conn)
            .unwrap_or(0);

        Ok(count > 0)
    }

    /// Check if user has a specific permission in an organization
    pub fn user_has_permission_in_organization(
        pool: &DbPool,
        user_id: String,
        organization_id: String,
        permission_name: &str,
    ) -> Result<bool> {
        let mut conn = pool.get()?;

        let count = user_organizations::table
            .inner_join(sys_model_has_roles::table.on(
                sys_model_has_roles::model_id.eq(user_organizations::id)
                    .and(sys_model_has_roles::model_type.eq("UserOrganization"))
            ))
            .inner_join(sys_roles::table.on(sys_roles::id.eq(sys_model_has_roles::role_id)))
            .inner_join(sys_model_has_permissions::table.on(
                sys_model_has_permissions::model_id.eq(sys_roles::id)
                    .and(sys_model_has_permissions::model_type.eq("Role"))
            ))
            .inner_join(sys_permissions::table.on(sys_permissions::id.eq(sys_model_has_permissions::permission_id)))
            .filter(user_organizations::user_id.eq(user_id))
            .filter(user_organizations::organization_id.eq(organization_id))
            .filter(sys_permissions::resource.eq(permission_name.split('.').nth(0).unwrap_or("")))
            .filter(sys_permissions::action.eq(permission_name.split('.').nth(1).unwrap_or("")))
            .filter(user_organizations::is_active.eq(true))
            .count()
            .get_result::<i64>(&mut conn)
            .unwrap_or(0);

        Ok(count > 0)
    }

    /// Assign a role to user in organization
    pub fn assign_role_to_user_organization(
        pool: &DbPool,
        user_organization_id: String,
        role_id: String,
        created_by_id: DieselUlid,
    ) -> Result<()> {
        use diesel::insert_into;
        use chrono::Utc;
        use crate::app::models::sys_model_has_role::SysModelHasRole;

        let mut conn = pool.get()?;
        let now = Utc::now();

        let new_role = SysModelHasRole {
            id: DieselUlid::new(),
            model_type: "UserOrganization".to_string(),
            model_id: DieselUlid::from_string(&user_organization_id).unwrap(),
            role_id: DieselUlid::from_string(&role_id).unwrap(),
            scope_type: None,
            scope_id: None,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            created_by_id,
            updated_by_id: created_by_id,
            deleted_by_id: None,
        };

        insert_into(sys_model_has_roles::table)
            .values(&new_role)
            .on_conflict((sys_model_has_roles::model_type, sys_model_has_roles::model_id, sys_model_has_roles::role_id))
            .do_nothing()
            .execute(&mut conn)?;

        Ok(())
    }

    /// Remove a role from user in organization
    pub fn remove_role_from_user_organization(
        pool: &DbPool,
        user_organization_id: String,
        role_id: String,
    ) -> Result<()> {
        let mut conn = pool.get()?;

        diesel::delete(sys_model_has_roles::table)
            .filter(sys_model_has_roles::model_type.eq("UserOrganization"))
            .filter(sys_model_has_roles::model_id.eq(user_organization_id))
            .filter(sys_model_has_roles::role_id.eq(role_id))
            .execute(&mut conn)?;

        Ok(())
    }

    // ABAC Methods for UserOrganization

    /// Get ABAC attributes for this user organization relationship
    pub fn get_abac_attributes(&self) -> HashMap<String, Value> {
        let mut attributes = HashMap::new();

        attributes.insert("user_organization_id".to_string(), json!(self.id.to_string()));
        attributes.insert("user_id".to_string(), json!(self.user_id.clone()));
        attributes.insert("organization_id".to_string(), json!(self.organization_id.clone()));
        attributes.insert("organization_position_id".to_string(), json!(self.organization_position_id.clone()));
        attributes.insert("is_active".to_string(), json!(self.is_active));
        attributes.insert("started_at".to_string(), json!(self.started_at.to_rfc3339()));

        if let Some(ended_at) = self.ended_at {
            attributes.insert("ended_at".to_string(), json!(ended_at.to_rfc3339()));
        }

        // Add temporal attributes
        let now = Utc::now();
        let duration_days = (now - self.started_at).num_days();
        attributes.insert("tenure_days".to_string(), json!(duration_days));
        attributes.insert("is_current".to_string(), json!(self.ended_at.is_none()));

        // Add derived attributes
        attributes.insert("employment_status".to_string(), json!(
            if self.is_active && self.ended_at.is_none() {
                "active"
            } else if !self.is_active {
                "inactive"
            } else {
                "terminated"
            }
        ));

        attributes
    }

    /// Check if user can access resource based on organization hierarchy
    pub fn can_access_in_hierarchy(
        &self,
        pool: &DbPool,
        target_organization_id: String,
        access_level: u8, // 1 = same org, 2 = child orgs, 3 = parent orgs
    ) -> Result<bool> {
        match access_level {
            1 => Ok(self.organization_id.to_string() == target_organization_id),
            2 => {
                let mut conn = pool.get()?;
                // Check if target is a child organization
                // Note: Using raw SQL for CTE as Diesel doesn't support CTEs directly
                use diesel::sql_query;
                let result = sql_query(
                    r#"
                    WITH RECURSIVE org_hierarchy AS (
                        SELECT id, parent_id FROM organizations WHERE id = $1
                        UNION ALL
                        SELECT o.id, o.parent_id
                        FROM organizations o
                        INNER JOIN org_hierarchy oh ON o.parent_id = oh.id
                    )
                    SELECT COUNT(*) as count FROM org_hierarchy WHERE id = $2
                    "#
                )
                .bind::<diesel::sql_types::Text, _>(self.organization_id.clone())
                .bind::<diesel::sql_types::Text, _>(target_organization_id.clone())
                .get_result::<CountResult>(&mut conn)
                .unwrap_or(CountResult { count: 0 });

                let count = result.count;

                Ok(count > 0)
            }
            3 => {
                let mut conn = pool.get()?;
                // Check if target is a parent organization
                // Note: Using raw SQL for CTE as Diesel doesn't support CTEs directly
                use diesel::sql_query;
                let result = sql_query(
                    r#"
                    WITH RECURSIVE parent_hierarchy AS (
                        SELECT id, parent_id FROM organizations WHERE id = $1
                        UNION ALL
                        SELECT o.id, o.parent_id
                        FROM organizations o
                        INNER JOIN parent_hierarchy ph ON ph.parent_id = o.id
                    )
                    SELECT COUNT(*) as count FROM parent_hierarchy WHERE id = $2
                    "#
                )
                .bind::<diesel::sql_types::Text, _>(self.organization_id.clone())
                .bind::<diesel::sql_types::Text, _>(target_organization_id)
                .get_result::<CountResult>(&mut conn)
                .unwrap_or(CountResult { count: 0 });

                let count = result.count;

                Ok(count > 0)
            }
            _ => Ok(false),
        }
    }

    /// Activate user organization relationship
    pub fn activate(&mut self, pool: &DbPool) -> Result<()> {
        let mut conn = pool.get()?;
        self.is_active = true;
        self.updated_at = Utc::now();

        diesel::update(user_organizations::table.filter(user_organizations::id.eq(self.id)))
            .set((
                user_organizations::is_active.eq(true),
                user_organizations::updated_at.eq(self.updated_at),
            ))
            .execute(&mut conn)?;

        Ok(())
    }

    /// Deactivate user organization relationship
    pub fn deactivate(&mut self, pool: &DbPool) -> Result<()> {
        let mut conn = pool.get()?;
        self.is_active = false;
        self.ended_at = Some(Utc::now());
        self.updated_at = Utc::now();

        diesel::update(user_organizations::table.filter(user_organizations::id.eq(self.id)))
            .set((
                user_organizations::is_active.eq(false),
                user_organizations::ended_at.eq(self.ended_at),
                user_organizations::updated_at.eq(self.updated_at),
            ))
            .execute(&mut conn)?;

        Ok(())
    }

    /// Transfer user to different organization
    pub fn transfer_to_organization(
        &mut self,
        pool: &DbPool,
        new_organization_id: String,
        new_organization_position_id: String,
    ) -> Result<()> {
        // End current relationship
        self.deactivate(pool)?;

        // Create new relationship
        let new_user_org = UserOrganization::new(
            self.user_id.to_string(),
            new_organization_id,
            new_organization_position_id,
            Some(Utc::now()),
            "system".to_string(),
            "system".to_string(),
        );

        let mut conn = pool.get()?;

        let new_user_org_insertable = new_user_org;

        diesel::insert_into(user_organizations::table)
            .values(&new_user_org_insertable)
            .execute(&mut conn)?;

        Ok(())
    }
}

impl crate::app::query_builder::Queryable for UserOrganization {
    fn table_name() -> &'static str {
        "user_organizations"
    }

    fn allowed_filters() -> Vec<&'static str> {
        vec![
            "id",
            "user_id",
            "organization_id",
            "organization_position_id",
            "is_active",
            "started_at",
            "ended_at",
            "created_at",
            "updated_at",
        ]
    }

    fn allowed_sorts() -> Vec<&'static str> {
        vec![
            "id",
            "user_id",
            "organization_id",
            "organization_position_id",
            "is_active",
            "started_at",
            "ended_at",
            "created_at",
            "updated_at",
        ]
    }

    fn allowed_fields() -> Vec<&'static str> {
        vec![
            "id",
            "user_id",
            "organization_id",
            "organization_position_id",
            "is_active",
            "started_at",
            "ended_at",
            "created_at",
            "updated_at",
        ]
    }

    fn default_sort() -> Option<(&'static str, SortDirection)> {
        Some(("created_at", SortDirection::Desc))
    }

    fn allowed_includes() -> Vec<&'static str> {
        vec![
            "user",
            "organization",
            "position",
            "createdBy",
            "updatedBy",
            "deletedBy",
            "createdBy.organizations",
            "updatedBy.organizations",
            "deletedBy.organizations",
            "createdBy.organizations.position",
            "updatedBy.organizations.position",
            "deletedBy.organizations.position",
            "createdBy.organizations.position.level",
            "updatedBy.organizations.position.level",
            "deletedBy.organizations.position.level",
        ]
    }
}

impl crate::app::query_builder::Includable for UserOrganization {
    fn load_relationships(ids: &[String], includes: &[String], _conn: &mut diesel::pg::PgConnection) -> anyhow::Result<()> {
        use crate::app::query_builder::audit_loader::AuditRelationshipLoader;

        for include in includes {
            match include.as_str() {
                "user" => {
                    use crate::schema::sys_users;
                    use crate::app::models::user::User;
                    use crate::app::models::StringResult;

                    let user_ids: Vec<String> = diesel::sql_query(
                        "SELECT DISTINCT user_id as value FROM user_organizations WHERE id = ANY($1)"
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(ids)
                    .load::<StringResult>(_conn)?
                    .into_iter()
                    .map(|r| r.value)
                    .collect();

                    if !user_ids.is_empty() {
                        let user_records: Vec<User> = sys_users::table
                            .filter(sys_users::id.eq_any(&user_ids))
                            .select(User::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} users for {} user_organizations", user_records.len(), ids.len());
                    }
                },
                "organization" => {
                    use crate::schema::organizations;
                    use crate::app::models::organization::Organization;
                    use crate::app::models::StringResult;

                    let org_ids: Vec<String> = diesel::sql_query(
                        "SELECT DISTINCT organization_id as value FROM user_organizations WHERE id = ANY($1)"
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(ids)
                    .load::<StringResult>(_conn)?
                    .into_iter()
                    .map(|r| r.value)
                    .collect();

                    if !org_ids.is_empty() {
                        let org_records: Vec<Organization> = organizations::table
                            .filter(organizations::id.eq_any(&org_ids))
                            .select(Organization::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} organizations for {} user_organizations", org_records.len(), ids.len());
                    }
                },
                "position" => {
                    use crate::schema::organization_positions;
                    use crate::app::models::organization_position::OrganizationPosition;
                    use crate::app::models::StringResult;

                    let position_ids: Vec<String> = diesel::sql_query(
                        "SELECT DISTINCT organization_position_id as value FROM user_organizations WHERE id = ANY($1)"
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(ids)
                    .load::<StringResult>(_conn)?
                    .into_iter()
                    .map(|r| r.value)
                    .collect();

                    if !position_ids.is_empty() {
                        let position_records: Vec<OrganizationPosition> = organization_positions::table
                            .filter(organization_positions::id.eq_any(&position_ids))
                            .select(OrganizationPosition::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} positions for {} user_organizations", position_records.len(), ids.len());
                    }
                },
                "createdBy" | "updatedBy" | "deletedBy" |
                "createdBy.organizations" | "updatedBy.organizations" | "deletedBy.organizations" |
                "createdBy.organizations.position" | "updatedBy.organizations.position" | "deletedBy.organizations.position" |
                "createdBy.organizations.position.level" | "updatedBy.organizations.position.level" | "deletedBy.organizations.position.level" => {
                    AuditRelationshipLoader::load_audit_relationships("user_organizations", ids, &[include.to_string()], _conn)?;
                },
                _ => {
                    tracing::warn!("Unknown relationship: {}", include);
                }
            }
        }
        Ok(())
    }

    fn build_join_clause(relationship: &str, main_table: &str) -> Option<String> {
        match relationship {
            "user" => {
                Some(format!("LEFT JOIN sys_users ON {}.user_id = sys_users.id", main_table))
            },
            "organization" => {
                Some(format!("LEFT JOIN organizations ON {}.organization_id = organizations.id", main_table))
            },
            "position" => {
                Some(format!("LEFT JOIN organization_positions ON {}.organization_position_id = organization_positions.id", main_table))
            },
            "createdBy" => {
                Some(format!("LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id", main_table))
            },
            "updatedBy" => {
                Some(format!("LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id", main_table))
            },
            "deletedBy" => {
                Some(format!("LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id", main_table))
            },
            "createdBy.organizations" => {
                Some(format!("LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id LEFT JOIN user_organizations AS created_by_orgs ON created_by.id = created_by_orgs.user_id LEFT JOIN organizations AS created_by_org ON created_by_orgs.organization_id = created_by_org.id", main_table))
            },
            "updatedBy.organizations" => {
                Some(format!("LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id LEFT JOIN user_organizations AS updated_by_orgs ON updated_by.id = updated_by_orgs.user_id LEFT JOIN organizations AS updated_by_org ON updated_by_orgs.organization_id = updated_by_org.id", main_table))
            },
            "deletedBy.organizations" => {
                Some(format!("LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id LEFT JOIN user_organizations AS deleted_by_orgs ON deleted_by.id = deleted_by_orgs.user_id LEFT JOIN organizations AS deleted_by_org ON deleted_by_orgs.organization_id = deleted_by_org.id", main_table))
            },
            "createdBy.organizations.position" => {
                Some(format!("LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id LEFT JOIN user_organizations AS created_by_orgs ON created_by.id = created_by_orgs.user_id LEFT JOIN organizations AS created_by_org ON created_by_orgs.organization_id = created_by_org.id LEFT JOIN organization_positions AS created_by_pos ON created_by_orgs.organization_position_id = created_by_pos.id", main_table))
            },
            "updatedBy.organizations.position" => {
                Some(format!("LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id LEFT JOIN user_organizations AS updated_by_orgs ON updated_by.id = updated_by_orgs.user_id LEFT JOIN organizations AS updated_by_org ON updated_by_orgs.organization_id = updated_by_org.id LEFT JOIN organization_positions AS updated_by_pos ON updated_by_orgs.organization_position_id = updated_by_pos.id", main_table))
            },
            "deletedBy.organizations.position" => {
                Some(format!("LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id LEFT JOIN user_organizations AS deleted_by_orgs ON deleted_by.id = deleted_by_orgs.user_id LEFT JOIN organizations AS deleted_by_org ON deleted_by_orgs.organization_id = deleted_by_org.id LEFT JOIN organization_positions AS deleted_by_pos ON deleted_by_orgs.organization_position_id = deleted_by_pos.id", main_table))
            },
            "createdBy.organizations.position.level" => {
                Some(format!("LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id LEFT JOIN user_organizations AS created_by_orgs ON created_by.id = created_by_orgs.user_id LEFT JOIN organizations AS created_by_org ON created_by_orgs.organization_id = created_by_org.id LEFT JOIN organization_positions AS created_by_pos ON created_by_orgs.organization_position_id = created_by_pos.id LEFT JOIN organization_position_levels AS created_by_level ON created_by_pos.organization_position_level_id = created_by_level.id", main_table))
            },
            "updatedBy.organizations.position.level" => {
                Some(format!("LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id LEFT JOIN user_organizations AS updated_by_orgs ON updated_by.id = updated_by_orgs.user_id LEFT JOIN organizations AS updated_by_org ON updated_by_orgs.organization_id = updated_by_org.id LEFT JOIN organization_positions AS updated_by_pos ON updated_by_orgs.organization_position_id = updated_by_pos.id LEFT JOIN organization_position_levels AS updated_by_level ON updated_by_pos.organization_position_level_id = updated_by_level.id", main_table))
            },
            "deletedBy.organizations.position.level" => {
                Some(format!("LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id LEFT JOIN user_organizations AS deleted_by_orgs ON deleted_by.id = deleted_by_orgs.user_id LEFT JOIN organizations AS deleted_by_org ON deleted_by_orgs.organization_id = deleted_by_org.id LEFT JOIN organization_positions AS deleted_by_pos ON deleted_by_orgs.organization_position_id = deleted_by_pos.id LEFT JOIN organization_position_levels AS deleted_by_level ON deleted_by_pos.organization_position_level_id = deleted_by_level.id", main_table))
            },
            _ => None
        }
    }

    fn get_foreign_key(relationship: &str) -> Option<String> {
        match relationship {
            "user" => Some("user_id".to_string()),
            "organization" => Some("organization_id".to_string()),
            "position" => Some("organization_position_id".to_string()),
            "createdBy" | "updatedBy" | "deletedBy" => Some("id".to_string()),
            _ => None
        }
    }

    fn should_eager_load(relationship: &str) -> bool {
        matches!(relationship, "user" | "organization" | "position")
    }
}

// Implement the query builder service for UserOrganization
crate::impl_query_builder_service!(UserOrganization);

impl HasModelType for UserOrganization {
    fn model_type() -> &'static str {
        "UserOrganization"
    }
}

impl HasRoles for UserOrganization {
    fn model_id(&self) -> String {
        self.id.to_string()
    }
}

impl crate::app::models::activity_log::HasId for UserOrganization {
    fn id(&self) -> String {
        self.id.to_string()
    }
}