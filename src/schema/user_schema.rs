use async_graphql::{Context, Object, Result, ID};
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::user::{User, UserGraphQL, CreateUserInput, UpdateUserInput, LoginInput, LoginPayload};
use crate::auth::{self, Claims};
use bcrypt::{hash, verify};


pub struct UserQuery;

#[Object]
impl UserQuery {
    async fn current_user(&self, ctx: &Context<'_>) -> Result<UserGraphQL> {
        let claims = ctx.data::<Claims>().map_err(|_| "Unauthorized")?;
        let pool = ctx.data::<PgPool>()?;
        let user_id = Uuid::parse_str(&claims.sub)?;
        let user = sqlx::query_as::<_, UserGraphQL>("SELECT id, username, email, role, created_at, updated_at FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_one(pool)
            .await?;
        Ok(user)
    }

    async fn users(&self, ctx: &Context<'_>) -> Result<Vec<UserGraphQL>> {
        let claims = ctx.data::<Claims>().map_err(|e| {
            eprintln!("Error getting claims from context: {:?}", e);
            "Unauthorized"
        })?;
        println!("Claims in users resolver: {:?}", claims);
        if claims.role != "admin" {
            return Err("Forbidden: Only admins can view all users".into());
        }
        let pool = ctx.data::<PgPool>()?;
        let users = sqlx::query_as::<_, UserGraphQL>("SELECT id, username, email, role, created_at, updated_at FROM users")
            .fetch_all(pool)
            .await?;
        Ok(users)
    }

    async fn user(&self, ctx: &Context<'_>, id: ID) -> Result<UserGraphQL> {
        let pool = ctx.data::<PgPool>()?;
        let user_id = Uuid::parse_str(&id)?;
        let user = sqlx::query_as::<_, UserGraphQL>("SELECT id, username, email, role, created_at, updated_at FROM users WHERE id = $1")
            .bind(user_id)
            .fetch_one(pool)
            .await?;
        Ok(user)
    }
}

pub struct UserMutation;

#[Object]
impl UserMutation {
    async fn login(&self, ctx: &Context<'_>, input: LoginInput) -> Result<LoginPayload> {
        let pool = ctx.data::<PgPool>()?;

        let user_from_db = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = $1")
            .bind(&input.username)
            .fetch_optional(pool)
            .await?;

        let user_from_db = match user_from_db {
            Some(user) => user,
            None => return Err("Invalid username or password".into()),
        };

        let user = UserGraphQL {
            id: user_from_db.id,
            username: user_from_db.username,
            email: user_from_db.email,
            role: user_from_db.role,
            created_at: user_from_db.created_at,
            updated_at: user_from_db.updated_at,
        };

        let valid_password = verify(&input.password, &user_from_db.password_hash)?;

        if !valid_password {
            return Err("Invalid username or password".into());
        }

        let token = auth::create_token(&user.id.to_string(), &user.role).await?;

        Ok(LoginPayload { token, user })
    }

    async fn create_user(&self, ctx: &Context<'_>, input: CreateUserInput) -> Result<UserGraphQL> {
        let claims = ctx.data::<Claims>().map_err(|_| "Unauthorized")?; // Check authentication
        if claims.role != "admin" {
            return Err("Forbidden: Only admins can create users".into()); // Check role
        }

        let pool = ctx.data::<PgPool>()?;
        let hashed_password = hash(&input.password_hash, 12)?; // Hash the password
 
        let user = sqlx::query_as::<_, UserGraphQL>(
            "INSERT INTO users (username, email, password_hash, role) VALUES ($1, $2, $3, $4) RETURNING id, username, email, role, created_at, updated_at"
        )
        .bind(input.username)
        .bind(input.email)
        .bind(hashed_password) // Use the hashed password
        .bind(input.role.unwrap_or_else(|| "user".to_string()))
        .fetch_one(pool)
        .await?;
        Ok(user)
    }

    async fn update_user(&self, ctx: &Context<'_>, input: UpdateUserInput) -> Result<UserGraphQL> {
        let pool = ctx.data::<PgPool>()?;
        let user_id = Uuid::parse_str(&input.id)?;
        let mut query = "UPDATE users SET ".to_string();
        let mut bindings = Vec::new();
        let mut i = 1;

        if let Some(username) = input.username {
            query.push_str(&format!("username = ${}, ", i));
            bindings.push(username);
            i += 1;
        }
        if let Some(email) = input.email {
            query.push_str(&format!("email = ${}, ", i));
            bindings.push(email);
            i += 1;
        }
        if let Some(password_hash) = input.password_hash {
            query.push_str(&format!("password_hash = ${}, ", i));
            bindings.push(password_hash);
            i += 1;
        }
        if let Some(role) = input.role {
            query.push_str(&format!("role = ${}, ", i));
            bindings.push(role);
            i += 1;
        }

        query.truncate(query.len() - 2); // Remove trailing ", "
        query.push_str(&format!(" WHERE id = ${} RETURNING id, username, email, role, created_at, updated_at", i));
        bindings.push(user_id.to_string()); // Bind user_id as string for simplicity with dynamic query

        let mut q = sqlx::query_as::<_, UserGraphQL>(&query);
        for binding in bindings {
            q = q.bind(binding);
        }
        let user = q.fetch_one(pool).await?;
        Ok(user)
    }

    async fn delete_user(&self, ctx: &Context<'_>, id: ID) -> Result<bool> {
        let pool = ctx.data::<PgPool>()?;
        let user_id = Uuid::parse_str(&id)?;
        let result = sqlx::query!("DELETE FROM users WHERE id = $1", user_id)
            .execute(pool)
            .await?;
        Ok(result.rows_affected() == 1)
    }
}