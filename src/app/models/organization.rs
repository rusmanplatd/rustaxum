use super::{DieselUlid, DecimalWrapper};
use serde::{Deserialize, Serialize};
use diesel::prelude::*;
use chrono::{DateTime, Utc, NaiveDate};
use utoipa::ToSchema;
use crate::app::query_builder::{SortDirection};
use super::{HasModelType, HasRoles};
use serde_json::Value as JsonValue;

/// Organization model representing an organizational entity
/// Contains organizational information including hierarchy and metadata
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Queryable, Identifiable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::organizations)]
pub struct Organization {
    /// Unique identifier for the organization
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub id: DieselUlid,
    /// Reference to the organization domain
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub domain_id: DieselUlid,
    /// Parent organization ID for hierarchical structure
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub parent_id: Option<DieselUlid>,
    /// Reference to the organization type
    #[schema(example = "01ARZ3NDEKTSV4RRFFQ69G5FAV")]
    pub type_id: DieselUlid,
    #[schema(example = "ENG-001")]
    pub code: Option<String>,
    /// Organization name
    #[schema(example = "Engineering Department")]
    pub name: String,
    /// Organization address
    #[schema(example = "123 Main St, City, Country")]
    pub address: Option<String>,
    /// Authorized capital amount
    pub authorized_capital: Option<DecimalWrapper>,
    /// Business activities description
    pub business_activities: Option<String>,
    /// Contact persons information (JSON)
    pub contact_persons: Option<JsonValue>,
    /// Optional description of the organization
    #[schema(example = "Software engineering and development department")]
    pub description: Option<String>,
    /// Organization email
    #[schema(example = "engineering@company.com")]
    pub email: Option<String>,
    /// Date of establishment
    pub establishment_date: Option<NaiveDate>,
    /// Governance structure (JSON)
    pub governance_structure: Option<JsonValue>,
    /// Legal status
    pub legal_status: Option<String>,
    /// Paid capital amount
    pub paid_capital: Option<DecimalWrapper>,
    /// Hierarchical path
    pub path: Option<String>,
    /// Organization phone
    #[schema(example = "+1234567890")]
    pub phone: Option<String>,
    /// Registration number
    pub registration_number: Option<String>,
    /// Tax number
    pub tax_number: Option<String>,
    /// Organization website
    #[schema(example = "https://engineering.company.com")]
    pub website: Option<String>,
    /// Whether the organization is currently active
    #[schema(example = true)]
    pub is_active: bool,
    /// Creation timestamp
    #[schema(example = "2023-01-01T00:00:00Z")]
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    #[schema(example = "2023-01-01T00:00:00Z")]
    pub updated_at: DateTime<Utc>,
    /// Soft delete timestamp
    pub deleted_at: Option<DateTime<Utc>>,
    /// User who created this organization
    pub created_by_id: DieselUlid,
    /// User who last updated this organization
    pub updated_by_id: DieselUlid,
    /// User who deleted this organization
    pub deleted_by_id: Option<DieselUlid>,
}

/// Create organization payload for service layer
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateOrganization {
    pub domain_id: DieselUlid,
    pub type_id: DieselUlid,
    pub name: String,
    pub parent_id: Option<DieselUlid>,
    pub code: Option<String>,
    pub address: Option<String>,
    pub authorized_capital: Option<DecimalWrapper>,
    pub business_activities: Option<String>,
    pub contact_persons: Option<JsonValue>,
    pub description: Option<String>,
    pub email: Option<String>,
    pub establishment_date: Option<NaiveDate>,
    pub governance_structure: Option<JsonValue>,
    pub legal_status: Option<String>,
    pub paid_capital: Option<DecimalWrapper>,
    pub path: Option<String>,
    pub phone: Option<String>,
    pub registration_number: Option<String>,
    pub tax_number: Option<String>,
    pub website: Option<String>,
}

/// Update organization payload for service layer
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct UpdateOrganization {
    pub domain_id: Option<DieselUlid>,
    pub type_id: Option<DieselUlid>,
    pub name: Option<String>,
    pub parent_id: Option<Option<DieselUlid>>,
    pub code: Option<Option<String>>,
    pub address: Option<Option<String>>,
    pub authorized_capital: Option<Option<DecimalWrapper>>,
    pub business_activities: Option<Option<String>>,
    pub contact_persons: Option<Option<JsonValue>>,
    pub description: Option<Option<String>>,
    pub email: Option<Option<String>>,
    pub establishment_date: Option<Option<NaiveDate>>,
    pub governance_structure: Option<Option<JsonValue>>,
    pub legal_status: Option<Option<String>>,
    pub paid_capital: Option<Option<DecimalWrapper>>,
    pub path: Option<Option<String>>,
    pub phone: Option<Option<String>>,
    pub registration_number: Option<Option<String>>,
    pub tax_number: Option<Option<String>>,
    pub website: Option<Option<String>>,
    pub is_active: Option<bool>,
}

/// Organization response payload for API endpoints
#[derive(Debug, Serialize, ToSchema)]
pub struct OrganizationResponse {
    pub id: DieselUlid,
    pub domain_id: DieselUlid,
    pub parent_id: Option<DieselUlid>,
    pub type_id: DieselUlid,
    pub code: Option<String>,
    pub name: String,
    pub address: Option<String>,
    pub authorized_capital: Option<DecimalWrapper>,
    pub business_activities: Option<String>,
    pub contact_persons: Option<JsonValue>,
    pub description: Option<String>,
    pub email: Option<String>,
    pub establishment_date: Option<NaiveDate>,
    pub governance_structure: Option<JsonValue>,
    pub legal_status: Option<String>,
    pub paid_capital: Option<DecimalWrapper>,
    pub path: Option<String>,
    pub phone: Option<String>,
    pub registration_number: Option<String>,
    pub tax_number: Option<String>,
    pub website: Option<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub created_by_id: DieselUlid,
    pub updated_by_id: DieselUlid,
    pub deleted_by_id: Option<DieselUlid>,
}

impl Organization {
    pub fn new(create_org: CreateOrganization, created_by: DieselUlid) -> Self {
        let now = Utc::now();
        Organization {
            id: DieselUlid::new(),
            domain_id: create_org.domain_id,
            parent_id: create_org.parent_id,
            type_id: create_org.type_id,
            code: create_org.code,
            name: create_org.name,
            address: create_org.address,
            authorized_capital: create_org.authorized_capital,
            business_activities: create_org.business_activities,
            contact_persons: create_org.contact_persons,
            description: create_org.description,
            email: create_org.email,
            establishment_date: create_org.establishment_date,
            governance_structure: create_org.governance_structure,
            legal_status: create_org.legal_status,
            paid_capital: create_org.paid_capital,
            path: create_org.path,
            phone: create_org.phone,
            registration_number: create_org.registration_number,
            tax_number: create_org.tax_number,
            website: create_org.website,
            is_active: true,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            created_by_id: created_by.clone(),
            updated_by_id: created_by,
            deleted_by_id: None,
        }
    }

    pub fn to_response(&self) -> OrganizationResponse {
        OrganizationResponse {
            id: self.id,
            domain_id: self.domain_id,
            parent_id: self.parent_id,
            type_id: self.type_id,
            code: self.code.clone(),
            name: self.name.clone(),
            address: self.address.clone(),
            authorized_capital: self.authorized_capital.clone(),
            business_activities: self.business_activities.clone(),
            contact_persons: self.contact_persons.clone(),
            description: self.description.clone(),
            email: self.email.clone(),
            establishment_date: self.establishment_date,
            governance_structure: self.governance_structure.clone(),
            legal_status: self.legal_status.clone(),
            paid_capital: self.paid_capital.clone(),
            path: self.path.clone(),
            phone: self.phone.clone(),
            registration_number: self.registration_number.clone(),
            tax_number: self.tax_number.clone(),
            website: self.website.clone(),
            is_active: self.is_active,
            created_at: self.created_at,
            updated_at: self.updated_at,
            deleted_at: self.deleted_at,
            created_by_id: self.created_by_id,
            updated_by_id: self.updated_by_id,
            deleted_by_id: self.deleted_by_id,
        }
    }
}

impl HasModelType for Organization {
    fn model_type() -> &'static str {
        "Organization"
    }
}

impl HasRoles for Organization {
    fn model_id(&self) -> String {
        self.id.to_string()
    }
}

impl crate::app::models::activity_log::HasId for Organization {
    fn id(&self) -> String {
        self.id.to_string()
    }
}


impl crate::app::query_builder::Queryable for Organization {
    fn table_name() -> &'static str {
        "organizations"
    }

    fn allowed_filters() -> Vec<&'static str> {
        vec![
            "id",
            "domain_id",
            "parent_id",
            "type_id",
            "code",
            "name",
            "address",
            "email",
            "phone",
            "legal_status",
            "registration_number",
            "tax_number",
            "website",
            "is_active",
            "created_at",
            "updated_at",
            "deleted_at",
            "created_by_id",
            "updated_by_id",
            "deleted_by_id",
        ]
    }

    fn allowed_sorts() -> Vec<&'static str> {
        vec![
            "id",
            "domain_id",
            "parent_id",
            "type_id",
            "code",
            "name",
            "address",
            "email",
            "phone",
            "legal_status",
            "registration_number",
            "tax_number",
            "website",
            "is_active",
            "created_at",
            "updated_at",
            "deleted_at",
            "created_by_id",
            "updated_by_id",
            "deleted_by_id",
        ]
    }

    fn allowed_fields() -> Vec<&'static str> {
        vec![
            "id",
            "domain_id",
            "parent_id",
            "type_id",
            "code",
            "name",
            "address",
            "authorized_capital",
            "business_activities",
            "contact_persons",
            "description",
            "email",
            "establishment_date",
            "governance_structure",
            "legal_status",
            "paid_capital",
            "path",
            "phone",
            "registration_number",
            "tax_number",
            "website",
            "is_active",
            "created_at",
            "updated_at",
            "deleted_at",
            "created_by_id",
            "updated_by_id",
            "deleted_by_id",
        ]
    }

    fn default_sort() -> Option<(&'static str, SortDirection)> {
        Some(("name", SortDirection::Asc))
    }

    fn allowed_includes() -> Vec<&'static str> {
        vec![
            "roles",
            "permissions",
            "roles.permissions",
            "permissions.roles",
            "roles.organization",
            "permissions.organization",
            "authorizationContext",
            "scopedRoles",
            "scopedPermissions",
            "domain",
            "type",
            "parent",
            "children",
            "levels",
            "positions",
            "users",
            "positions.level",
            "users.roles",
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

// Implement the enhanced filtering trait
impl crate::app::query_builder::Filterable for Organization {
    fn apply_basic_filter(column: &str, operator: &str, value: &serde_json::Value) -> String {
        match operator {
            "=" => format!("{} = {}", column, Self::format_filter_value(value)),
            "!=" => format!("{} != {}", column, Self::format_filter_value(value)),
            _ => format!("{} {} {}", column, operator, Self::format_filter_value(value))
        }
    }
}

// Implement the enhanced sorting trait
impl crate::app::query_builder::Sortable for Organization {
    fn apply_basic_sort(column: &str, direction: &str) -> String {
        format!("{} {}", column, direction)
    }
}

// Implement the relationship inclusion trait
impl crate::app::query_builder::Includable for Organization {
    fn load_relationships(ids: &[String], includes: &[String], _conn: &mut diesel::pg::PgConnection) -> anyhow::Result<()> {
        for include in includes {
            match include.as_str() {
                "roles" => {
                    crate::app::query_builder::RolePermissionLoader::load_model_roles("organizations", ids, _conn)?;
                },
                "permissions" => {
                    crate::app::query_builder::RolePermissionLoader::load_model_permissions("organizations", ids, _conn)?;
                },
                "roles.permissions" => {
                    crate::app::query_builder::RolePermissionLoader::load_model_roles_with_permissions("organizations", ids, _conn)?;
                },
                "permissions.roles" => {
                    crate::app::query_builder::RolePermissionLoader::load_model_permissions_with_roles("organizations", ids, _conn)?;
                },
                "roles.organization" => {
                    crate::app::query_builder::RolePermissionLoader::load_roles_with_organization("organizations", ids, _conn)?;
                },
                "permissions.organization" => {
                    crate::app::query_builder::RolePermissionLoader::load_permissions_with_organization("organizations", ids, _conn)?;
                },
                "authorizationContext" => {
                    crate::app::query_builder::RolePermissionLoader::load_complete_authorization_context("organizations", ids, _conn)?;
                },
                "scopedRoles" => {
                    crate::app::query_builder::RolePermissionLoader::load_scoped_roles("organizations", ids, _conn)?;
                },
                "scopedPermissions" => {
                    crate::app::query_builder::RolePermissionLoader::load_scoped_permissions("organizations", ids, _conn)?;
                },
                "domain" => {
                    use crate::schema::organization_domains;
                    use crate::app::models::organization_domain::OrganizationDomain;
                    use crate::app::models::StringResult;

                    let org_domain_ids: Vec<String> = diesel::sql_query(
                        "SELECT DISTINCT domain_id as value FROM organizations WHERE id = ANY($1)"
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(ids)
                    .load::<StringResult>(_conn)?
                    .into_iter()
                    .map(|r| r.value)
                    .collect();

                    if !org_domain_ids.is_empty() {
                        let domain_records: Vec<OrganizationDomain> = organization_domains::table
                            .filter(organization_domains::id.eq_any(&org_domain_ids))
                            .select(OrganizationDomain::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} domains for {} organizations", domain_records.len(), ids.len());
                    }
                },
                "type" => {
                    use crate::schema::organization_types;
                    use crate::app::models::organization_type::OrganizationType;
                    use crate::app::models::StringResult;

                    let org_type_ids: Vec<String> = diesel::sql_query(
                        "SELECT DISTINCT type_id as value FROM organizations WHERE id = ANY($1)"
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(ids)
                    .load::<StringResult>(_conn)?
                    .into_iter()
                    .map(|r| r.value)
                    .collect();

                    if !org_type_ids.is_empty() {
                        let type_records: Vec<OrganizationType> = organization_types::table
                            .filter(organization_types::id.eq_any(&org_type_ids))
                            .select(OrganizationType::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} types for {} organizations", type_records.len(), ids.len());
                    }
                },
                "parent" => {
                    use crate::schema::organizations;
                    use crate::app::models::organization::Organization;
                    use crate::app::models::StringResult;

                    let parent_ids: Vec<String> = diesel::sql_query(
                        "SELECT DISTINCT parent_id as value FROM organizations WHERE id = ANY($1) AND parent_id IS NOT NULL"
                    )
                    .bind::<diesel::sql_types::Array<diesel::sql_types::Text>, _>(ids)
                    .load::<StringResult>(_conn)?
                    .into_iter()
                    .map(|r| r.value)
                    .collect();

                    if !parent_ids.is_empty() {
                        let parent_records: Vec<Organization> = organizations::table
                            .filter(organizations::id.eq_any(&parent_ids))
                            .select(Organization::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} parent organizations for {} organizations", parent_records.len(), ids.len());
                    }
                },
                "children" => {
                    use crate::schema::organizations;
                    use crate::app::models::organization::Organization;

                    let children_records: Vec<Organization> = organizations::table
                        .filter(organizations::parent_id.eq_any(ids))
                        .select(Organization::as_select())
                        .load(_conn)?;

                    tracing::debug!("Loaded {} child organizations for {} organizations", children_records.len(), ids.len());
                },
                "levels" => {
                    use crate::schema::organization_position_levels;
                    use crate::app::models::organization_position_level::OrganizationPositionLevel;

                    let level_records: Vec<OrganizationPositionLevel> = organization_position_levels::table
                        .filter(organization_position_levels::organization_id.eq_any(ids))
                        .select(OrganizationPositionLevel::as_select())
                        .load(_conn)?;

                    tracing::debug!("Loaded {} position levels for {} organizations", level_records.len(), ids.len());
                },
                "positions" => {
                    use crate::schema::organization_positions;
                    use crate::app::models::organization_position::OrganizationPosition;

                    let position_records: Vec<OrganizationPosition> = organization_positions::table
                        .filter(organization_positions::organization_id.eq_any(ids))
                        .select(OrganizationPosition::as_select())
                        .load(_conn)?;

                    tracing::debug!("Loaded {} positions for {} organizations", position_records.len(), ids.len());
                },
                "users" => {
                    use crate::schema::user_organizations;
                    use crate::schema::sys_users;
                    use crate::app::models::user_organization::UserOrganization;
                    use crate::app::models::user::User;

                    let user_org_records: Vec<UserOrganization> = user_organizations::table
                        .filter(user_organizations::organization_id.eq_any(ids))
                        .select(UserOrganization::as_select())
                        .load(_conn)?;

                    let user_ids: Vec<String> = user_org_records.iter()
                        .map(|uo| uo.user_id.to_string())
                        .collect();

                    if !user_ids.is_empty() {
                        let user_records: Vec<User> = sys_users::table
                            .filter(sys_users::id.eq_any(&user_ids))
                            .select(User::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} users for {} organizations", user_records.len(), ids.len());
                    }
                },
                "positions.level" => {
                    use crate::schema::organization_positions;
                    use crate::schema::organization_position_levels;
                    use crate::app::models::organization_position::OrganizationPosition;
                    use crate::app::models::organization_position_level::OrganizationPositionLevel;

                    let position_records: Vec<OrganizationPosition> = organization_positions::table
                        .filter(organization_positions::organization_id.eq_any(ids))
                        .select(OrganizationPosition::as_select())
                        .load(_conn)?;

                    let level_ids: Vec<String> = position_records.iter()
                        .map(|p| p.organization_position_level_id.to_string())
                        .collect();

                    if !level_ids.is_empty() {
                        let level_records: Vec<OrganizationPositionLevel> = organization_position_levels::table
                            .filter(organization_position_levels::id.eq_any(&level_ids))
                            .select(OrganizationPositionLevel::as_select())
                            .load(_conn)?;

                        tracing::debug!("Loaded {} positions and {} levels for {} organizations",
                            position_records.len(), level_records.len(), ids.len());
                    }
                },
                "users.roles" => {
                    use crate::schema::user_organizations;
                    use crate::schema::sys_users;
                    use crate::app::models::user_organization::UserOrganization;
                    use crate::app::models::user::User;

                    let user_org_records: Vec<UserOrganization> = user_organizations::table
                        .filter(user_organizations::organization_id.eq_any(ids))
                        .select(UserOrganization::as_select())
                        .load(_conn)?;

                    let user_ids: Vec<String> = user_org_records.iter()
                        .map(|uo| uo.user_id.to_string())
                        .collect();

                    if !user_ids.is_empty() {
                        let user_records: Vec<User> = sys_users::table
                            .filter(sys_users::id.eq_any(&user_ids))
                            .select(User::as_select())
                            .load(_conn)?;

                        let user_id_strings: Vec<String> = user_records.iter()
                            .map(|u| u.id.to_string())
                            .collect();

                        crate::app::query_builder::RolePermissionLoader::load_model_roles("sys_users", &user_id_strings, _conn)?;

                        tracing::debug!("Loaded {} users with roles for {} organizations", user_records.len(), ids.len());
                    }
                },
                "createdBy" | "updatedBy" | "deletedBy" |
                "createdBy.organizations" | "updatedBy.organizations" | "deletedBy.organizations" |
                "createdBy.organizations.position" | "updatedBy.organizations.position" | "deletedBy.organizations.position" |
                "createdBy.organizations.position.level" | "updatedBy.organizations.position.level" | "deletedBy.organizations.position.level" => {
                    crate::app::query_builder::audit_loader::AuditRelationshipLoader::load_audit_relationships("organizations", ids, &[include.to_string()], _conn)?;
                },
                _ => {
                    tracing::warn!("Unknown relationship: {}", include);
                }
            }
        }
        Ok(())
    }

    fn get_foreign_key(relationship: &str) -> Option<String> {
        match relationship {
            "domain" => Some("domain_id".to_string()),
            "type" => Some("type_id".to_string()),
            "parent" => Some("parent_id".to_string()),
            "children" => Some("parent_id".to_string()),
            "levels" => Some("organization_id".to_string()),
            "positions" => Some("organization_id".to_string()),
            "users" => Some("user_organizations.organization_id".to_string()),
            "createdBy" => Some("created_by_id".to_string()),
            "updatedBy" => Some("updated_by_id".to_string()),
            "deletedBy" => Some("deleted_by_id".to_string()),
            _ => None
        }
    }

    fn build_join_clause(relationship: &str, main_table: &str) -> Option<String> {
        match relationship {
            "domain" => {
                Some(format!(
                    "LEFT JOIN organization_domains ON {}.domain_id = organization_domains.id AND organization_domains.deleted_at IS NULL",
                    main_table
                ))
            },
            "type" => {
                Some(format!(
                    "LEFT JOIN organization_types ON {}.type_id = organization_types.id AND organization_types.deleted_at IS NULL",
                    main_table
                ))
            },
            "parent" => {
                Some(format!(
                    "LEFT JOIN organizations AS parent_org ON {}.parent_id = parent_org.id AND parent_org.deleted_at IS NULL",
                    main_table
                ))
            },
            "children" => {
                Some(format!(
                    "LEFT JOIN organizations AS child_orgs ON {}.id = child_orgs.parent_id AND child_orgs.deleted_at IS NULL",
                    main_table
                ))
            },
            "levels" => {
                Some(format!(
                    "LEFT JOIN organization_position_levels ON {}.id = organization_position_levels.organization_id AND organization_position_levels.deleted_at IS NULL",
                    main_table
                ))
            },
            "positions" => {
                Some(format!(
                    "LEFT JOIN organization_positions ON {}.id = organization_positions.organization_id AND organization_positions.deleted_at IS NULL",
                    main_table
                ))
            },
            "users" => {
                Some(format!(
                    "LEFT JOIN user_organizations ON {}.id = user_organizations.organization_id LEFT JOIN sys_users ON user_organizations.user_id = sys_users.id",
                    main_table
                ))
            },
            "positions.level" => {
                Some(format!(
                    "LEFT JOIN organization_positions ON {}.id = organization_positions.organization_id AND organization_positions.deleted_at IS NULL LEFT JOIN organization_position_levels ON organization_positions.organization_position_level_id = organization_position_levels.id AND organization_position_levels.deleted_at IS NULL",
                    main_table
                ))
            },
            "users.roles" => {
                Some(format!(
                    "LEFT JOIN user_organizations ON {}.id = user_organizations.organization_id LEFT JOIN sys_users ON user_organizations.user_id = sys_users.id LEFT JOIN sys_model_has_roles ON sys_users.id = sys_model_has_roles.model_id AND sys_model_has_roles.model_type = 'User' LEFT JOIN sys_roles ON sys_model_has_roles.role_id = sys_roles.id",
                    main_table
                ))
            },
            "createdBy" => {
                Some(format!(
                    "LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id",
                    main_table
                ))
            },
            "updatedBy" => {
                Some(format!(
                    "LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id",
                    main_table
                ))
            },
            "deletedBy" => {
                Some(format!(
                    "LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id",
                    main_table
                ))
            },
            "createdBy.organizations" => {
                Some(format!(
                    "LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id LEFT JOIN user_organizations AS created_by_user_orgs ON created_by.id = created_by_user_orgs.user_id LEFT JOIN organizations AS created_by_orgs ON created_by_user_orgs.organization_id = created_by_orgs.id",
                    main_table
                ))
            },
            "updatedBy.organizations" => {
                Some(format!(
                    "LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id LEFT JOIN user_organizations AS updated_by_user_orgs ON updated_by.id = updated_by_user_orgs.user_id LEFT JOIN organizations AS updated_by_orgs ON updated_by_user_orgs.organization_id = updated_by_orgs.id",
                    main_table
                ))
            },
            "deletedBy.organizations" => {
                Some(format!(
                    "LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id LEFT JOIN user_organizations AS deleted_by_user_orgs ON deleted_by.id = deleted_by_user_orgs.user_id LEFT JOIN organizations AS deleted_by_orgs ON deleted_by_user_orgs.organization_id = deleted_by_orgs.id",
                    main_table
                ))
            },
            "createdBy.organizations.position" => {
                Some(format!(
                    "LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id LEFT JOIN user_organizations AS created_by_user_orgs ON created_by.id = created_by_user_orgs.user_id LEFT JOIN organizations AS created_by_orgs ON created_by_user_orgs.organization_id = created_by_orgs.id LEFT JOIN organization_positions AS created_by_positions ON created_by_user_orgs.organization_position_id = created_by_positions.id",
                    main_table
                ))
            },
            "updatedBy.organizations.position" => {
                Some(format!(
                    "LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id LEFT JOIN user_organizations AS updated_by_user_orgs ON updated_by.id = updated_by_user_orgs.user_id LEFT JOIN organizations AS updated_by_orgs ON updated_by_user_orgs.organization_id = updated_by_orgs.id LEFT JOIN organization_positions AS updated_by_positions ON updated_by_user_orgs.organization_position_id = updated_by_positions.id",
                    main_table
                ))
            },
            "deletedBy.organizations.position" => {
                Some(format!(
                    "LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id LEFT JOIN user_organizations AS deleted_by_user_orgs ON deleted_by.id = deleted_by_user_orgs.user_id LEFT JOIN organizations AS deleted_by_orgs ON deleted_by_user_orgs.organization_id = deleted_by_orgs.id LEFT JOIN organization_positions AS deleted_by_positions ON deleted_by_user_orgs.organization_position_id = deleted_by_positions.id",
                    main_table
                ))
            },
            "createdBy.organizations.position.level" => {
                Some(format!(
                    "LEFT JOIN sys_users AS created_by ON {}.created_by_id = created_by.id LEFT JOIN user_organizations AS created_by_user_orgs ON created_by.id = created_by_user_orgs.user_id LEFT JOIN organizations AS created_by_orgs ON created_by_user_orgs.organization_id = created_by_orgs.id LEFT JOIN organization_positions AS created_by_positions ON created_by_user_orgs.organization_position_id = created_by_positions.id LEFT JOIN organization_position_levels AS created_by_levels ON created_by_positions.organization_position_level_id = created_by_levels.id",
                    main_table
                ))
            },
            "updatedBy.organizations.position.level" => {
                Some(format!(
                    "LEFT JOIN sys_users AS updated_by ON {}.updated_by_id = updated_by.id LEFT JOIN user_organizations AS updated_by_user_orgs ON updated_by.id = updated_by_user_orgs.user_id LEFT JOIN organizations AS updated_by_orgs ON updated_by_user_orgs.organization_id = updated_by_orgs.id LEFT JOIN organization_positions AS updated_by_positions ON updated_by_user_orgs.organization_position_id = updated_by_positions.id LEFT JOIN organization_position_levels AS updated_by_levels ON updated_by_positions.organization_position_level_id = updated_by_levels.id",
                    main_table
                ))
            },
            "deletedBy.organizations.position.level" => {
                Some(format!(
                    "LEFT JOIN sys_users AS deleted_by ON {}.deleted_by_id = deleted_by.id LEFT JOIN user_organizations AS deleted_by_user_orgs ON deleted_by.id = deleted_by_user_orgs.user_id LEFT JOIN organizations AS deleted_by_orgs ON deleted_by_user_orgs.organization_id = deleted_by_orgs.id LEFT JOIN organization_positions AS deleted_by_positions ON deleted_by_user_orgs.organization_position_id = deleted_by_positions.id LEFT JOIN organization_position_levels AS deleted_by_levels ON deleted_by_positions.organization_position_level_id = deleted_by_levels.id",
                    main_table
                ))
            },
            _ => None
        }
    }

    fn should_eager_load(relationship: &str) -> bool {
        matches!(relationship, "domain" | "type" | "positions" | "users")
    }
}

// Implement the query builder service for Organization
crate::impl_query_builder_service!(Organization);
