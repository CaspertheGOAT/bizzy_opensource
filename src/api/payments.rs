use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post, put};
use axum::{Json, Router};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Sha256, Sha512};
use uuid::Uuid;

use crate::AppState;
use crate::api::invoices;
use crate::api::money::normalize_account;
use crate::auth::{AdminUser, AuthUser};
use crate::error::{AppError, AppResult};

type HmacSha256 = Hmac<Sha256>;
type HmacSha512 = Hmac<Sha512>;

pub const ALL_PROVIDERS: &[&str] = &["mpesa", "paystack", "flutterwave", "stripe", "pesapal"];

pub fn router() -> Router<AppState> {
    Router::new()
        // Safe public summary for all authenticated workspace members (cashiers, managers, admins)
        .route("/providers", get(list_public_providers))
        // Admin-only gateway configuration & API key management (secrets masked on read)
        .route("/integrations", get(list_integrations))
        .route("/integrations/{provider}", put(upsert_integration))
        .route("/integrations/{provider}/test", post(test_integration))
        // Payment request initiation, listing, status queries & sandbox simulation
        .route("/requests", get(list_payment_requests))
        .route("/requests/{id}", get(get_payment_request))
        .route("/requests/{id}/verify", post(verify_payment_request))
        .route("/requests/{id}/simulate", post(simulate_payment_request))
        .route("/collect", post(collect_payment))
        .route("/mpesa/stk-push", post(initiate_mpesa_stk_push))
        // Public provider webhooks / IPN endpoints (verified per-provider via signature / secret / status query)
        .route("/webhooks/mpesa", post(webhook_mpesa))
        .route("/webhooks/paystack", post(webhook_paystack))
        .route("/webhooks/flutterwave", post(webhook_flutterwave))
        .route("/webhooks/stripe", post(webhook_stripe))
        .route(
            "/webhooks/pesapal",
            get(webhook_pesapal_get).post(webhook_pesapal_post),
        )
}

// =============================================================================
// Data Models & Provider Metadata
// =============================================================================

#[derive(Debug, Clone)]
struct ProviderDescriptor {
    id: &'static str,
    name: &'static str,
    short_name: &'static str,
    tagline: &'static str,
    region: &'static str,
    flows: &'static [&'static str],
    default_settlement_account: &'static str,
    webhook_path: &'static str,
    secret_keys: &'static [&'static str],
}

fn provider_descriptor(provider: &str) -> AppResult<ProviderDescriptor> {
    match provider {
        "mpesa" => Ok(ProviderDescriptor {
            id: "mpesa",
            name: "M-Pesa (Safaricom Daraja)",
            short_name: "M-Pesa",
            tagline: "Instant Lipa Na M-Pesa Express STK Push directly to customer phones",
            region: "Kenya / East Africa",
            flows: &["stk_push"],
            default_settlement_account: "Mpesa",
            webhook_path: "/api/payments/webhooks/mpesa",
            secret_keys: &[
                "consumer_key",
                "consumer_secret",
                "passkey",
                "webhook_secret",
            ],
        }),
        "paystack" => Ok(ProviderDescriptor {
            id: "paystack",
            name: "Paystack",
            short_name: "Paystack",
            tagline: "Cards, M-Pesa Mobile Money, Bank Transfer & USSD across Africa",
            region: "Kenya, Nigeria, Ghana, South Africa, Cote d'Ivoire",
            flows: &["checkout_link", "stk_push"],
            default_settlement_account: "Bank",
            webhook_path: "/api/payments/webhooks/paystack",
            secret_keys: &["secret_key", "webhook_secret"],
        }),
        "flutterwave" => Ok(ProviderDescriptor {
            id: "flutterwave",
            name: "Flutterwave",
            short_name: "Flutterwave",
            tagline: "Pan-African checkout supporting Cards, M-Pesa, Airtel Money, Bank & USSD",
            region: "Africa & Global (30+ countries)",
            flows: &["checkout_link"],
            default_settlement_account: "Bank",
            webhook_path: "/api/payments/webhooks/flutterwave",
            secret_keys: &["secret_key", "encryption_key", "webhook_secret"],
        }),
        "stripe" => Ok(ProviderDescriptor {
            id: "stripe",
            name: "Stripe",
            short_name: "Stripe",
            tagline: "Global card payments, Apple Pay, Google Pay & hosted Checkout links",
            region: "Global (135+ currencies)",
            flows: &["checkout_link"],
            default_settlement_account: "Bank",
            webhook_path: "/api/payments/webhooks/stripe",
            secret_keys: &["secret_key", "webhook_secret"],
        }),
        "pesapal" => Ok(ProviderDescriptor {
            id: "pesapal",
            name: "Pesapal (v3 API)",
            short_name: "Pesapal",
            tagline: "East Africa hosted payments for M-Pesa, Airtel Money, Visa & Mastercard",
            region: "Kenya, Uganda, Tanzania, Rwanda, Malawi, Zambia",
            flows: &["checkout_link"],
            default_settlement_account: "Bank",
            webhook_path: "/api/payments/webhooks/pesapal",
            secret_keys: &["consumer_key", "consumer_secret", "webhook_secret"],
        }),
        _ => Err(AppError::bad_request(format!(
            "Unsupported payment provider '{provider}'. Valid providers: {}",
            ALL_PROVIDERS.join(", ")
        ))),
    }
}

#[derive(Debug, Clone)]
struct StoredIntegration {
    provider: String,
    enabled: bool,
    environment: String,
    simulate_locally: bool,
    public_config: Map<String, Value>,
    secrets: Map<String, Value>,
    last_tested_at: Option<String>,
    last_test_status: String,
    last_test_message: String,
    updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PublicProviderSummary {
    pub provider: String,
    pub name: String,
    pub short_name: String,
    pub tagline: String,
    pub region: String,
    pub enabled: bool,
    pub configured: bool,
    pub ready: bool,
    pub environment: String,
    pub simulate_locally: bool,
    pub flows: Vec<String>,
    pub supports_stk_push: bool,
    pub supports_checkout_link: bool,
    pub settlement_account: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct IntegrationAdminView {
    pub provider: String,
    pub name: String,
    pub short_name: String,
    pub tagline: String,
    pub region: String,
    pub enabled: bool,
    pub configured: bool,
    pub ready: bool,
    pub environment: String,
    pub simulate_locally: bool,
    pub flows: Vec<String>,
    pub webhook_path: String,
    pub public_config: Value,
    pub masked_secrets: Value,
    pub secret_flags: Value,
    pub last_tested_at: Option<String>,
    pub last_test_status: String,
    pub last_test_message: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentRequestRecord {
    pub id: String,
    pub reference: String,
    pub provider: String,
    pub flow: String,
    pub environment: String,
    pub simulated: bool,
    pub status: String,
    pub amount_cents: i64,
    pub currency_code: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_email: String,
    pub description: String,
    pub source_type: String,
    pub source_id: Option<String>,
    pub contact_id: Option<String>,
    pub provider_request_id: String,
    pub provider_merchant_id: String,
    pub provider_receipt: String,
    pub checkout_url: String,
    pub target_account: String,
    pub ledger_transaction_id: Option<String>,
    pub auto_reconcile: bool,
    pub failure_reason: String,
    pub created_at: String,
    pub updated_at: String,
    pub completed_at: Option<String>,
}

// =============================================================================
// Settings & Integration Management Endpoints
// =============================================================================

async fn list_public_providers(
    _auth: AuthUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<PublicProviderSummary>>> {
    let list = state
        .db
        .with_conn(|conn| {
            let mut out = Vec::with_capacity(ALL_PROVIDERS.len());
            for provider_id in ALL_PROVIDERS {
                let stored = load_integration(conn, provider_id)?;
                out.push(to_public_summary(&stored)?);
            }
            Ok(out)
        })
        .await?;
    Ok(Json(list))
}

async fn list_integrations(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<IntegrationAdminView>>> {
    let list = state
        .db
        .with_conn(|conn| {
            let mut out = Vec::with_capacity(ALL_PROVIDERS.len());
            for provider_id in ALL_PROVIDERS {
                let stored = load_integration(conn, provider_id)?;
                out.push(to_admin_view(&stored)?);
            }
            Ok(out)
        })
        .await?;
    Ok(Json(list))
}

#[derive(Debug, Deserialize)]
struct UpsertIntegrationRequest {
    enabled: bool,
    environment: String,
    #[serde(default)]
    simulate_locally: bool,
    #[serde(default)]
    public_config: Value,
    #[serde(default)]
    secrets: HashMap<String, String>,
    #[serde(default)]
    clear_secrets: Vec<String>,
}

async fn upsert_integration(
    AdminUser(admin): AdminUser,
    State(state): State<AppState>,
    Path(provider): Path<String>,
    Json(payload): Json<UpsertIntegrationRequest>,
) -> AppResult<Json<IntegrationAdminView>> {
    let provider_norm = provider.trim().to_lowercase();
    let desc = provider_descriptor(&provider_norm)?;

    let env = match payload.environment.trim().to_lowercase().as_str() {
        "sandbox" | "test" => "sandbox".to_string(),
        "live" | "production" => "live".to_string(),
        _ => {
            return Err(AppError::bad_request(
                "Environment must be 'sandbox' or 'live'.",
            ));
        }
    };

    if env == "live" && payload.simulate_locally {
        return Err(AppError::bad_request(
            "Local sandbox simulator cannot be enabled when Environment is set to Live.",
        ));
    }

    let mut clean_public = default_public_config(&provider_norm);
    if let Some(obj) = payload.public_config.as_object() {
        for (k, v) in obj {
            clean_public.insert(k.clone(), v.clone());
        }
    }
    validate_public_config(&provider_norm, &mut clean_public)?;

    let view = state
        .db
        .with_conn(move |conn| {
            let existing = load_integration(conn, &provider_norm)?;
            let mut merged_secrets = existing.secrets;

            for key_to_clear in &payload.clear_secrets {
                merged_secrets.remove(key_to_clear);
            }
            for &allowed_key in desc.secret_keys {
                if let Some(val) = payload.secrets.get(allowed_key) {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        merged_secrets
                            .insert(allowed_key.to_string(), Value::String(trimmed.to_string()));
                    }
                }
            }

            let public_json = serde_json::to_string(&Value::Object(clean_public)).map_err(|e| {
                AppError::internal(format!("Failed to serialize public config: {e}"))
            })?;
            let secrets_json = serde_json::to_string(&Value::Object(merged_secrets))
                .map_err(|e| AppError::internal(format!("Failed to serialize secrets: {e}")))?;
            let now = Utc::now().to_rfc3339();

            conn.execute(
                "INSERT INTO payment_integrations (
                    provider, enabled, environment, simulate_locally,
                    public_config_json, secrets_json, updated_by, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(provider) DO UPDATE SET
                    enabled = excluded.enabled,
                    environment = excluded.environment,
                    simulate_locally = excluded.simulate_locally,
                    public_config_json = excluded.public_config_json,
                    secrets_json = excluded.secrets_json,
                    updated_by = excluded.updated_by,
                    updated_at = excluded.updated_at",
                params![
                    provider_norm,
                    if payload.enabled { 1 } else { 0 },
                    env,
                    if payload.simulate_locally { 1 } else { 0 },
                    public_json,
                    secrets_json,
                    admin.id,
                    now
                ],
            )?;

            let reloaded = load_integration(conn, &provider_norm)?;
            to_admin_view(&reloaded)
        })
        .await?;

    Ok(Json(view))
}

async fn test_integration(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(provider): Path<String>,
) -> AppResult<Json<Value>> {
    let provider_norm = provider.trim().to_lowercase();
    let _desc = provider_descriptor(&provider_norm)?;

    let stored = state
        .db
        .with_conn({
            let p = provider_norm.clone();
            move |conn| load_integration(conn, &p)
        })
        .await?;

    let (ok, message) = if stored.simulate_locally && stored.environment == "sandbox" {
        (
            true,
            format!(
                "Local Sandbox Simulator is active for {}. STK pushes and payment links will be simulated locally without hitting external APIs.",
                provider_descriptor(&provider_norm)?.name
            ),
        )
    } else {
        match run_provider_connection_test(&state.http, &stored).await {
            Ok(msg) => (true, msg),
            Err(err) => (false, err.to_string()),
        }
    };

    let now = Utc::now().to_rfc3339();
    let status_label = if ok { "ok" } else { "error" };
    let msg_clone = message.clone();
    let now_clone = now.clone();
    let p_clone = provider_norm.clone();

    let updated = state
        .db
        .with_conn(move |conn| {
            // Ensure row exists before recording test outcome
            conn.execute(
                "INSERT OR IGNORE INTO payment_integrations (provider, updated_at) VALUES (?1, ?2)",
                params![p_clone, now_clone],
            )?;
            conn.execute(
                "UPDATE payment_integrations
                 SET last_tested_at = ?1, last_test_status = ?2, last_test_message = ?3
                 WHERE provider = ?4",
                params![now_clone, status_label, msg_clone, p_clone],
            )?;
            let reloaded = load_integration(conn, &p_clone)?;
            to_admin_view(&reloaded)
        })
        .await?;

    Ok(Json(json!({
        "ok": ok,
        "status": status_label,
        "message": message,
        "tested_at": now,
        "integration": updated
    })))
}

// =============================================================================
// Customer Payment Initiation (STK Push & Hosted Checkouts)
// =============================================================================

#[derive(Debug, Deserialize)]
struct StkPushRequest {
    phone: String,
    amount_cents: Option<i64>,
    customer_name: Option<String>,
    customer_email: Option<String>,
    account_reference: Option<String>,
    description: Option<String>,
    invoice_id: Option<String>,
    contact_id: Option<String>,
    source_type: Option<String>,
    source_id: Option<String>,
    auto_reconcile: Option<bool>,
}

async fn initiate_mpesa_stk_push(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<StkPushRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    let collect = CollectPaymentRequest {
        provider: "mpesa".to_string(),
        flow: Some("stk_push".to_string()),
        amount_cents: payload.amount_cents,
        currency_code: None,
        customer_name: payload.customer_name,
        customer_phone: Some(payload.phone),
        customer_email: payload.customer_email,
        account_reference: payload.account_reference,
        description: payload.description,
        invoice_id: payload.invoice_id,
        contact_id: payload.contact_id,
        source_type: payload.source_type,
        source_id: payload.source_id,
        auto_reconcile: payload.auto_reconcile,
    };
    execute_collect_payment(user.id, state, collect).await
}

#[derive(Debug, Deserialize)]
struct CollectPaymentRequest {
    provider: String,
    flow: Option<String>,
    amount_cents: Option<i64>,
    currency_code: Option<String>,
    customer_name: Option<String>,
    customer_phone: Option<String>,
    customer_email: Option<String>,
    account_reference: Option<String>,
    description: Option<String>,
    invoice_id: Option<String>,
    contact_id: Option<String>,
    source_type: Option<String>,
    source_id: Option<String>,
    auto_reconcile: Option<bool>,
}

async fn collect_payment(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CollectPaymentRequest>,
) -> AppResult<(StatusCode, Json<Value>)> {
    execute_collect_payment(user.id, state, payload).await
}

struct ResolvedCollectContext {
    integration: StoredIntegration,
    amount_cents: i64,
    currency_code: String,
    company_name: String,
    customer_name: String,
    customer_phone: String,
    customer_email: String,
    account_reference: String,
    description: String,
    source_type: String,
    source_id: Option<String>,
    contact_id: Option<String>,
    target_account: String,
    auto_reconcile: bool,
}

async fn execute_collect_payment(
    user_id: String,
    state: AppState,
    payload: CollectPaymentRequest,
) -> AppResult<(StatusCode, Json<Value>)> {
    let provider = payload.provider.trim().to_lowercase();
    let desc = provider_descriptor(&provider)?;
    let requested_flow = payload
        .flow
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .unwrap_or_else(|| desc.flows[0].to_string());

    if !desc.flows.contains(&requested_flow.as_str()) {
        return Err(AppError::bad_request(format!(
            "Flow '{}' is not supported by {}. Supported flows: {}",
            requested_flow,
            desc.name,
            desc.flows.join(", ")
        )));
    }

    let ctx = state
        .db
        .with_conn({
            let provider = provider.clone();
            move |conn| {
                let integration = load_integration(conn, &provider)?;
                if !integration.enabled {
                    return Err(AppError::bad_request(format!(
                        "{} is currently disabled. Enable it in Settings → Payment Gateways first.",
                        desc.name
                    )));
                }
                if !is_provider_configured(&integration) {
                    return Err(AppError::bad_request(format!(
                        "{} API credentials are incomplete. Add your API keys in Settings → Payment Gateways.",
                        desc.name
                    )));
                }

                let (company_name, workspace_currency): (String, String) = conn.query_row(
                    "SELECT company_name, currency_code FROM settings WHERE id = 1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )?;

                let mut amount_cents = payload.amount_cents.unwrap_or(0);
                let mut customer_name = payload
                    .customer_name
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let mut customer_phone = payload
                    .customer_phone
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let mut customer_email = payload
                    .customer_email
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let mut description = payload
                    .description
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let mut account_reference = payload
                    .account_reference
                    .as_deref()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let mut source_type = payload
                    .source_type
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .unwrap_or("standalone")
                    .to_string();
                let mut source_id = payload
                    .source_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string);
                let mut contact_id = payload
                    .contact_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string);

                if let Some(inv_id) = payload
                    .invoice_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    let inv: Option<(String, String, Option<String>, String, i64)> = conn
                        .query_row(
                            "SELECT id, invoice_number, contact_id, contact_name_snapshot, total_cents
                             FROM invoices WHERE id = ?1",
                            params![inv_id],
                            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                        )
                        .optional()?;
                    let Some((id, inv_num, inv_contact_id, inv_contact_name, inv_total)) = inv else {
                        return Err(AppError::not_found("Invoice not found."));
                    };
                    let inv_status: String = conn.query_row(
                        "SELECT status FROM invoices WHERE id = ?1",
                        params![id],
                        |r| r.get(0),
                    )?;
                    if inv_status == "paid" {
                        return Err(AppError::conflict("This invoice is already marked as paid."));
                    }
                    if inv_status == "cancelled" {
                        return Err(AppError::bad_request(
                            "Cannot collect payment for a cancelled invoice.",
                        ));
                    }
                    source_type = "invoice".to_string();
                    source_id = Some(id);
                    if amount_cents <= 0 {
                        amount_cents = inv_total;
                    }
                    if customer_name.is_empty() {
                        customer_name = inv_contact_name;
                    }
                    if contact_id.is_none() {
                        contact_id = inv_contact_id;
                    }
                    if account_reference.is_empty() {
                        account_reference = inv_num.clone();
                    }
                    if description.is_empty() {
                        description = format!("Payment for {inv_num}");
                    }
                }

                if let Some(cid) = contact_id.as_deref()
                    && let Some((c_name, c_phone, c_email)) = conn
                        .query_row(
                            "SELECT name, phone, email FROM contacts WHERE id = ?1",
                            params![cid],
                            |r| {
                                Ok((
                                    r.get::<_, String>(0)?,
                                    r.get::<_, String>(1)?,
                                    r.get::<_, String>(2)?,
                                ))
                            },
                        )
                        .optional()?
                {
                    if customer_name.is_empty() {
                        customer_name = c_name;
                    }
                    if customer_phone.is_empty() {
                        customer_phone = c_phone;
                    }
                    if customer_email.is_empty() {
                        customer_email = c_email;
                    }
                }

                if amount_cents <= 0 {
                    return Err(AppError::bad_request(
                        "Payment amount must be greater than zero.",
                    ));
                }

                let currency_override = pub_str(&integration.public_config, "currency_override");
                let currency_code = payload
                    .currency_code
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_uppercase)
                    .or_else(|| {
                        if !currency_override.is_empty() {
                            Some(currency_override.to_uppercase())
                        } else {
                            None
                        }
                    })
                    .unwrap_or_else(|| {
                        if provider == "mpesa" {
                            "KES".to_string()
                        } else {
                            workspace_currency.to_uppercase()
                        }
                    });

                let prefix = pub_str(&integration.public_config, "account_reference_prefix");
                if account_reference.is_empty() {
                    account_reference = if prefix.is_empty() {
                        company_name.chars().take(12).collect()
                    } else {
                        prefix
                    };
                }
                if description.is_empty() {
                    description = format!("Payment to {company_name}");
                }

                let target_account = {
                    let configured = pub_str(&integration.public_config, "settlement_account");
                    if configured.is_empty() {
                        desc.default_settlement_account.to_string()
                    } else {
                        normalize_account(&configured)?
                    }
                };

                let auto_reconcile = payload.auto_reconcile.unwrap_or(source_type != "pos");

                Ok(ResolvedCollectContext {
                    integration,
                    amount_cents,
                    currency_code,
                    company_name,
                    customer_name,
                    customer_phone,
                    customer_email,
                    account_reference,
                    description,
                    source_type,
                    source_id,
                    contact_id,
                    target_account,
                    auto_reconcile,
                })
            }
        })
        .await?;

    // Validate provider-specific required customer fields
    let normalized_phone = if requested_flow == "stk_push" || provider == "mpesa" {
        if ctx.customer_phone.trim().is_empty() {
            return Err(AppError::bad_request(
                "Customer phone number is required for STK Push.",
            ));
        }
        normalize_kenyan_phone(&ctx.customer_phone)?
    } else {
        ctx.customer_phone.clone()
    };

    if matches!(provider.as_str(), "paystack" | "flutterwave")
        && ctx.customer_email.trim().is_empty()
    {
        return Err(AppError::bad_request(format!(
            "Customer email is required by {}.",
            desc.name
        )));
    }
    if !ctx.customer_email.is_empty() && !ctx.customer_email.contains('@') {
        return Err(AppError::bad_request(
            "Please provide a valid customer email address.",
        ));
    }

    let req_id = Uuid::new_v4().to_string();
    let short_uid = Uuid::new_v4().simple().to_string()[..8].to_uppercase();
    let reference = format!("BZY-{}-{short_uid}", provider.to_uppercase());
    let simulated = ctx.integration.simulate_locally && ctx.integration.environment == "sandbox";

    // Dispatch to real gateway API or local sandbox simulator
    let dispatch = if simulated {
        simulate_gateway_dispatch(&provider, &requested_flow, &reference, &normalized_phone)
    } else {
        dispatch_live_gateway_request(
            &state.http,
            &ctx,
            &requested_flow,
            &reference,
            &normalized_phone,
        )
        .await?
    };

    let now = Utc::now().to_rfc3339();
    let raw_json =
        serde_json::to_string(&dispatch.raw_response).unwrap_or_else(|_| "{}".to_string());
    let customer_message = dispatch.customer_message.clone();

    let record = state
        .db
        .with_conn(move |conn| {
            conn.execute(
                "INSERT INTO payment_requests (
                    id, reference, provider, flow, environment, simulated, status,
                    amount_cents, currency_code, customer_name, customer_phone, customer_email,
                    description, source_type, source_id, contact_id,
                    provider_request_id, provider_merchant_id, provider_receipt, checkout_url,
                    target_account, ledger_transaction_id, auto_reconcile, failure_reason,
                    raw_response_json, callback_payload_json, created_by, created_at, updated_at, completed_at
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, 'pending',
                    ?7, ?8, ?9, ?10, ?11,
                    ?12, ?13, ?14, ?15,
                    ?16, ?17, '', ?18,
                    ?19, NULL, ?20, '',
                    ?21, '{}', ?22, ?23, ?23, NULL
                 )",
                params![
                    req_id,
                    reference,
                    provider,
                    requested_flow,
                    ctx.integration.environment,
                    if simulated { 1 } else { 0 },
                    ctx.amount_cents,
                    ctx.currency_code,
                    ctx.customer_name,
                    normalized_phone,
                    ctx.customer_email,
                    ctx.description,
                    ctx.source_type,
                    ctx.source_id,
                    ctx.contact_id,
                    dispatch.provider_request_id,
                    dispatch.provider_merchant_id,
                    dispatch.checkout_url,
                    ctx.target_account,
                    if ctx.auto_reconcile { 1 } else { 0 },
                    raw_json,
                    user_id,
                    now
                ],
            )?;
            fetch_payment_request_by_id(conn, &req_id)?
                .ok_or_else(|| AppError::internal("Failed to load created payment request"))
        })
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "request": record,
            "customer_message": customer_message
        })),
    ))
}

// =============================================================================
// Listing, Fetching, Active Status Verification & Sandbox Simulation
// =============================================================================

#[derive(Debug, Deserialize)]
struct ListRequestsFilter {
    provider: Option<String>,
    status: Option<String>,
    source_type: Option<String>,
    source_id: Option<String>,
    q: Option<String>,
    limit: Option<i64>,
}

async fn list_payment_requests(
    _auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ListRequestsFilter>,
) -> AppResult<Json<Value>> {
    let data = state
        .db
        .with_conn(move |conn| {
            let provider = filter
                .provider
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "all")
                .map(str::to_lowercase);
            let status = filter
                .status
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "all")
                .map(str::to_lowercase);
            let source_type = filter
                .source_type
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty() && *s != "all")
                .map(str::to_lowercase);
            let source_id = filter
                .source_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string);
            let q = filter
                .q
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| format!("%{}%", s.to_lowercase()));
            let limit = filter.limit.unwrap_or(60).clamp(1, 200);

            let mut stmt = conn.prepare(
                "SELECT id, reference, provider, flow, environment, simulated, status,
                        amount_cents, currency_code, customer_name, customer_phone, customer_email,
                        description, source_type, source_id, contact_id,
                        provider_request_id, provider_merchant_id, provider_receipt, checkout_url,
                        target_account, ledger_transaction_id, auto_reconcile, failure_reason,
                        created_at, updated_at, completed_at
                 FROM payment_requests
                 WHERE (?1 IS NULL OR provider = ?1)
                   AND (?2 IS NULL OR status = ?2)
                   AND (?3 IS NULL OR source_type = ?3)
                   AND (?4 IS NULL OR source_id = ?4)
                   AND (?5 IS NULL
                        OR lower(reference) LIKE ?5
                        OR lower(customer_name) LIKE ?5
                        OR lower(customer_phone) LIKE ?5
                        OR lower(customer_email) LIKE ?5
                        OR lower(provider_receipt) LIKE ?5
                        OR lower(description) LIKE ?5)
                 ORDER BY created_at DESC
                 LIMIT ?6",
            )?;
            let rows = stmt.query_map(
                params![provider, status, source_type, source_id, q, limit],
                map_payment_request,
            )?;
            let mut items = Vec::new();
            for row in rows {
                items.push(row?);
            }

            let (total_succeeded_cents, pending_count, stk_count, succeeded_count): (i64, i64, i64, i64) =
                conn.query_row(
                    "SELECT
                        COALESCE(SUM(CASE WHEN status = 'succeeded' THEN amount_cents ELSE 0 END), 0),
                        COALESCE(SUM(CASE WHEN status IN ('pending', 'processing') THEN 1 ELSE 0 END), 0),
                        COALESCE(SUM(CASE WHEN flow = 'stk_push' THEN 1 ELSE 0 END), 0),
                        COALESCE(SUM(CASE WHEN status = 'succeeded' THEN 1 ELSE 0 END), 0)
                     FROM payment_requests",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )?;

            Ok(json!({
                "items": items,
                "summary": {
                    "total_succeeded_cents": total_succeeded_cents,
                    "pending_count": pending_count,
                    "stk_count": stk_count,
                    "succeeded_count": succeeded_count
                }
            }))
        })
        .await?;

    Ok(Json(data))
}

async fn get_payment_request(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<PaymentRequestRecord>> {
    let rec = state
        .db
        .with_conn(move |conn| fetch_payment_request_by_id(conn, &id))
        .await?
        .ok_or_else(|| AppError::not_found("Payment request not found."))?;
    Ok(Json(rec))
}

async fn verify_payment_request(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let (existing, integration) = state
        .db
        .with_conn({
            let id = id.clone();
            move |conn| {
                let rec = fetch_payment_request_by_id(conn, &id)?
                    .ok_or_else(|| AppError::not_found("Payment request not found."))?;
                let integ = load_integration(conn, &rec.provider)?;
                Ok((rec, integ))
            }
        })
        .await?;

    if matches!(existing.status.as_str(), "succeeded" | "cancelled") {
        return Ok(Json(json!({
            "request": existing,
            "message": format!("Payment is already {}.", existing.status)
        })));
    }

    if existing.simulated {
        return Ok(Json(json!({
            "request": existing,
            "message": "Sandbox simulator request is awaiting simulated approval or cancellation."
        })));
    }

    let check = query_live_gateway_status(&state.http, &integration, &existing).await?;
    let user_id = Some(user.id);
    let updated = apply_gateway_outcome(
        &state,
        &existing.id,
        &check.status,
        &check.receipt,
        &check.message,
        &check.raw_payload,
        user_id,
    )
    .await?;

    Ok(Json(json!({
        "request": updated,
        "message": check.message
    })))
}

#[derive(Debug, Deserialize)]
struct SimulateOutcomeRequest {
    outcome: String, // "succeeded" | "cancelled" | "failed"
    receipt_code: Option<String>,
    reason: Option<String>,
}

async fn simulate_payment_request(
    AuthUser(user): AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<SimulateOutcomeRequest>,
) -> AppResult<Json<Value>> {
    let existing = state
        .db
        .with_conn({
            let id = id.clone();
            move |conn| {
                fetch_payment_request_by_id(conn, &id)?
                    .ok_or_else(|| AppError::not_found("Payment request not found."))
            }
        })
        .await?;

    if !existing.simulated || existing.environment != "sandbox" {
        return Err(AppError::forbidden(
            "Payment simulation is only allowed for Sandbox Simulator requests.",
        ));
    }

    let outcome = match payload.outcome.trim().to_lowercase().as_str() {
        "succeeded" | "paid" | "success" => "succeeded",
        "cancelled" | "canceled" => "cancelled",
        "failed" | "declined" => "failed",
        _ => {
            return Err(AppError::bad_request(
                "Outcome must be 'succeeded', 'cancelled', or 'failed'.",
            ));
        }
    };

    let receipt = if outcome == "succeeded" {
        payload
            .receipt_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_uppercase)
            .unwrap_or_else(|| generate_simulated_receipt(&existing.provider))
    } else {
        String::new()
    };

    let reason = if outcome == "succeeded" {
        String::new()
    } else {
        payload
            .reason
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(if outcome == "cancelled" {
                "Customer cancelled the payment prompt."
            } else {
                "Insufficient balance or payment declined."
            })
            .to_string()
    };

    let sim_payload = json!({
        "simulated": true,
        "outcome": outcome,
        "receipt": receipt,
        "reason": reason,
        "at": Utc::now().to_rfc3339()
    });

    let updated = apply_gateway_outcome(
        &state,
        &existing.id,
        outcome,
        &receipt,
        &reason,
        &sim_payload,
        Some(user.id),
    )
    .await?;

    Ok(Json(json!({
        "request": updated,
        "message": if outcome == "succeeded" {
            format!("Simulated payment confirmed (Ref: {receipt}).")
        } else {
            format!("Simulated payment marked {outcome}.")
        }
    })))
}

// =============================================================================
// Public Webhook Receivers (M-Pesa, Paystack, Flutterwave, Stripe, Pesapal)
// =============================================================================

#[derive(Debug, Deserialize)]
struct WebhookTokenQuery {
    token: Option<String>,
}

/// Safaricom Daraja STK Push Callback receiver (`POST /api/payments/webhooks/mpesa`)
async fn webhook_mpesa(
    State(state): State<AppState>,
    Query(q): Query<WebhookTokenQuery>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> AppResult<Json<Value>> {
    // Optional shared secret validation when configured
    let expected_secret = state
        .db
        .with_conn(|conn| {
            let integ = load_integration(conn, "mpesa")?;
            Ok(secret_str(&integ.secrets, "webhook_secret"))
        })
        .await?;

    if !expected_secret.is_empty() {
        let provided = q
            .token
            .as_deref()
            .or_else(|| headers.get("x-webhook-token").and_then(|v| v.to_str().ok()))
            .unwrap_or("");
        if !constant_time_eq(expected_secret.as_bytes(), provided.as_bytes()) {
            return Err(AppError::unauthorized("Invalid M-Pesa webhook token."));
        }
    }

    let Some(cb) = body.pointer("/Body/stkCallback") else {
        return Err(AppError::bad_request("Missing Body.stkCallback payload."));
    };
    let checkout_req_id = cb
        .get("CheckoutRequestID")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if checkout_req_id.is_empty() {
        return Err(AppError::bad_request(
            "Missing CheckoutRequestID in callback.",
        ));
    }

    let result_code = cb
        .get("ResultCode")
        .and_then(|v| {
            v.as_i64()
                .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
        })
        .unwrap_or(-1);
    let result_desc = cb
        .get("ResultDesc")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let mut receipt = String::new();
    if let Some(items) = cb
        .pointer("/CallbackMetadata/Item")
        .and_then(Value::as_array)
    {
        for item in items {
            if item.get("Name").and_then(Value::as_str) == Some("MpesaReceiptNumber")
                && let Some(val) = item.get("Value").and_then(Value::as_str)
            {
                receipt = val.trim().to_uppercase();
            }
        }
    }

    let req_id_opt = state
        .db
        .with_conn({
            let cid = checkout_req_id.clone();
            move |conn| {
                conn.query_row(
                    "SELECT id FROM payment_requests WHERE provider = 'mpesa' AND provider_request_id = ?1",
                    params![cid],
                    |r| r.get::<_, String>(0),
                )
                .optional()
                .map_err(AppError::from)
            }
        })
        .await?;

    if let Some(req_id) = req_id_opt {
        let status = match result_code {
            0 => "succeeded",
            1032 => "cancelled",
            1037 => "expired",
            _ => "failed",
        };
        let reason = if status == "succeeded" {
            String::new()
        } else if result_desc.is_empty() {
            format!("Daraja ResultCode {result_code}")
        } else {
            result_desc
        };
        let _ =
            apply_gateway_outcome(&state, &req_id, status, &receipt, &reason, &body, None).await?;
    }

    // Daraja expects ResultCode: 0 acknowledgement
    Ok(Json(json!({
        "ResultCode": 0,
        "ResultDesc": "Accepted"
    })))
}

/// Paystack Webhook receiver (`POST /api/payments/webhooks/paystack`, HMAC-SHA512 verified)
async fn webhook_paystack(
    State(state): State<AppState>,
    headers: HeaderMap,
    raw_body: Bytes,
) -> AppResult<Json<Value>> {
    let signing_key = state
        .db
        .with_conn(|conn| {
            let integ = load_integration(conn, "paystack")?;
            let wh = secret_str(&integ.secrets, "webhook_secret");
            if !wh.is_empty() {
                Ok(wh)
            } else {
                Ok(secret_str(&integ.secrets, "secret_key"))
            }
        })
        .await?;

    if signing_key.is_empty() {
        return Err(AppError::unauthorized(
            "Paystack signing key is not configured.",
        ));
    }

    let sig_header = headers
        .get("x-paystack-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim();
    let sig_bytes = hex::decode(sig_header)
        .map_err(|_| AppError::unauthorized("Invalid Paystack webhook signature."))?;
    let mut mac = HmacSha512::new_from_slice(signing_key.as_bytes())
        .map_err(|_| AppError::internal("HMAC initialization failed"))?;
    mac.update(&raw_body);
    if mac.verify_slice(&sig_bytes).is_err() {
        return Err(AppError::unauthorized(
            "Paystack webhook signature verification failed.",
        ));
    }

    let body: Value = serde_json::from_slice(&raw_body)
        .map_err(|_| AppError::bad_request("Invalid Paystack webhook JSON."))?;
    let event = body.get("event").and_then(Value::as_str).unwrap_or("");
    let reference = body
        .pointer("/data/reference")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();

    if !reference.is_empty() {
        let req_id_opt = find_request_id_by_ref_or_provider(&state, "paystack", &reference).await?;
        if let Some(req_id) = req_id_opt {
            let receipt = body
                .pointer("/data/receipt_number")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .or_else(|| body.pointer("/data/reference").and_then(Value::as_str))
                .unwrap_or(&reference)
                .to_string();
            match event {
                "charge.success" => {
                    let _ = apply_gateway_outcome(
                        &state,
                        &req_id,
                        "succeeded",
                        &receipt,
                        "",
                        &body,
                        None,
                    )
                    .await?;
                }
                "charge.failed" => {
                    let reason = body
                        .pointer("/data/gateway_response")
                        .and_then(Value::as_str)
                        .unwrap_or("Paystack charge failed");
                    let _ =
                        apply_gateway_outcome(&state, &req_id, "failed", "", reason, &body, None)
                            .await?;
                }
                _ => {}
            }
        }
    }

    Ok(Json(json!({ "received": true })))
}

/// Flutterwave Webhook receiver (`POST /api/payments/webhooks/flutterwave`, `verif-hash` verified)
async fn webhook_flutterwave(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> AppResult<Json<Value>> {
    let expected_hash = state
        .db
        .with_conn(|conn| {
            let integ = load_integration(conn, "flutterwave")?;
            Ok(secret_str(&integ.secrets, "webhook_secret"))
        })
        .await?;

    if expected_hash.is_empty() {
        return Err(AppError::unauthorized(
            "Flutterwave webhook secret hash is not configured.",
        ));
    }
    let provided = headers
        .get("verif-hash")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .trim();
    if !constant_time_eq(expected_hash.as_bytes(), provided.as_bytes()) {
        return Err(AppError::unauthorized("Invalid Flutterwave verif-hash."));
    }

    let tx_ref = body
        .pointer("/data/tx_ref")
        .and_then(Value::as_str)
        .or_else(|| body.get("txRef").and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_string();

    if !tx_ref.is_empty()
        && let Some(req_id) =
            find_request_id_by_ref_or_provider(&state, "flutterwave", &tx_ref).await?
    {
        let status_raw = body
            .pointer("/data/status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        let receipt = body
            .pointer("/data/flw_ref")
            .and_then(Value::as_str)
            .unwrap_or(&tx_ref)
            .to_string();
        let mapped = match status_raw.as_str() {
            "successful" | "completed" => Some("succeeded"),
            "failed" => Some("failed"),
            "cancelled" => Some("cancelled"),
            _ => None,
        };
        if let Some(new_status) = mapped {
            let reason = body
                .pointer("/data/processor_response")
                .and_then(Value::as_str)
                .unwrap_or("");
            let _ = apply_gateway_outcome(
                &state,
                &req_id,
                new_status,
                if new_status == "succeeded" {
                    &receipt
                } else {
                    ""
                },
                if new_status == "succeeded" {
                    ""
                } else {
                    reason
                },
                &body,
                None,
            )
            .await?;
        }
    }

    Ok(Json(json!({ "received": true })))
}

/// Stripe Webhook receiver (`POST /api/payments/webhooks/stripe`, `Stripe-Signature` HMAC-SHA256 verified)
async fn webhook_stripe(
    State(state): State<AppState>,
    headers: HeaderMap,
    raw_body: Bytes,
) -> AppResult<Json<Value>> {
    let wh_secret = state
        .db
        .with_conn(|conn| {
            let integ = load_integration(conn, "stripe")?;
            Ok(secret_str(&integ.secrets, "webhook_secret"))
        })
        .await?;

    if wh_secret.is_empty() {
        return Err(AppError::unauthorized(
            "Stripe webhook signing secret is not configured.",
        ));
    }

    let sig_header = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    verify_stripe_signature(sig_header, &raw_body, &wh_secret)?;

    let body: Value = serde_json::from_slice(&raw_body)
        .map_err(|_| AppError::bad_request("Invalid Stripe webhook JSON."))?;
    let event_type = body.get("type").and_then(Value::as_str).unwrap_or("");
    let obj = body.pointer("/data/object");

    if let Some(obj) = obj {
        let session_id = obj.get("id").and_then(Value::as_str).unwrap_or("");
        let client_ref = obj
            .get("client_reference_id")
            .and_then(Value::as_str)
            .or_else(|| {
                obj.pointer("/metadata/bizzy_reference")
                    .and_then(Value::as_str)
            })
            .unwrap_or("");
        let lookup_key = if !client_ref.is_empty() {
            client_ref
        } else {
            session_id
        };
        if !lookup_key.is_empty()
            && let Some(req_id) =
                find_request_id_by_ref_or_provider(&state, "stripe", lookup_key).await?
        {
            match event_type {
                "checkout.session.completed" | "checkout.session.async_payment_succeeded" => {
                    let pay_status = obj
                        .get("payment_status")
                        .and_then(Value::as_str)
                        .unwrap_or("paid");
                    if pay_status == "paid" {
                        let receipt = obj
                            .get("payment_intent")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(session_id);
                        let _ = apply_gateway_outcome(
                            &state,
                            &req_id,
                            "succeeded",
                            receipt,
                            "",
                            &body,
                            None,
                        )
                        .await?;
                    }
                }
                "checkout.session.expired" => {
                    let _ = apply_gateway_outcome(
                        &state,
                        &req_id,
                        "expired",
                        "",
                        "Stripe Checkout session expired.",
                        &body,
                        None,
                    )
                    .await?;
                }
                "checkout.session.async_payment_failed" => {
                    let _ = apply_gateway_outcome(
                        &state,
                        &req_id,
                        "failed",
                        "",
                        "Stripe payment failed.",
                        &body,
                        None,
                    )
                    .await?;
                }
                _ => {}
            }
        }
    }

    Ok(Json(json!({ "received": true })))
}

#[derive(Debug, Deserialize)]
struct PesapalIpnParams {
    #[serde(rename = "OrderTrackingId", alias = "orderTrackingId")]
    order_tracking_id: Option<String>,
    #[serde(rename = "OrderMerchantReference", alias = "orderMerchantReference")]
    order_merchant_reference: Option<String>,
    #[serde(rename = "OrderNotificationType", alias = "orderNotificationType")]
    order_notification_type: Option<String>,
    token: Option<String>,
}

async fn webhook_pesapal_get(
    State(state): State<AppState>,
    Query(params): Query<PesapalIpnParams>,
) -> AppResult<Json<Value>> {
    handle_pesapal_ipn(state, params).await
}

async fn webhook_pesapal_post(
    State(state): State<AppState>,
    Query(q): Query<WebhookTokenQuery>,
    Json(mut params): Json<PesapalIpnParams>,
) -> AppResult<Json<Value>> {
    if params.token.is_none() {
        params.token = q.token;
    }
    handle_pesapal_ipn(state, params).await
}

async fn handle_pesapal_ipn(state: AppState, ipn: PesapalIpnParams) -> AppResult<Json<Value>> {
    let integ = state
        .db
        .with_conn(|conn| load_integration(conn, "pesapal"))
        .await?;
    let expected = secret_str(&integ.secrets, "webhook_secret");
    if !expected.is_empty() {
        let provided = ipn.token.as_deref().unwrap_or("");
        if !constant_time_eq(expected.as_bytes(), provided.as_bytes()) {
            return Err(AppError::unauthorized("Invalid Pesapal IPN token."));
        }
    }

    let tracking_id = ipn
        .order_tracking_id
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_string();
    let merchant_ref = ipn
        .order_merchant_reference
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_string();
    let lookup = if !merchant_ref.is_empty() {
        merchant_ref.as_str()
    } else {
        tracking_id.as_str()
    };

    if !lookup.is_empty()
        && let Some(req_id) = find_request_id_by_ref_or_provider(&state, "pesapal", lookup).await?
    {
        let rec = state
            .db
            .with_conn({
                let rid = req_id.clone();
                move |conn| fetch_payment_request_by_id(conn, &rid)
            })
            .await?;
        if let Some(rec) = rec
            && !rec.simulated
            && let Ok(check) = query_live_gateway_status(&state.http, &integ, &rec).await
        {
            let _ = apply_gateway_outcome(
                &state,
                &rec.id,
                &check.status,
                &check.receipt,
                &check.message,
                &check.raw_payload,
                None,
            )
            .await;
        }
    }

    Ok(Json(json!({
        "orderNotificationType": ipn.order_notification_type.unwrap_or_else(|| "IPNCHANGE".to_string()),
        "orderTrackingId": tracking_id,
        "orderMerchantReference": merchant_ref,
        "status": 200
    })))
}

// =============================================================================
// Idempotent Reconciliation Engine (Updates Request + Invoice + Ledger)
// =============================================================================

async fn apply_gateway_outcome(
    state: &AppState,
    request_id: &str,
    new_status: &str,
    receipt: &str,
    failure_reason: &str,
    callback_payload: &Value,
    user_id: Option<String>,
) -> AppResult<PaymentRequestRecord> {
    let req_id = request_id.to_string();
    let status = new_status.to_string();
    let receipt = receipt.trim().to_string();
    let failure_reason = failure_reason.trim().to_string();
    let cb_json = serde_json::to_string(callback_payload).unwrap_or_else(|_| "{}".to_string());

    state
        .db
        .with_conn(move |conn| {
            let tx = conn.transaction()?;
            let existing = fetch_payment_request_by_id(&tx, &req_id)?
                .ok_or_else(|| AppError::not_found("Payment request not found."))?;
            let now = Utc::now().to_rfc3339();
            let today = Utc::now().date_naive().format("%Y-%m-%d").to_string();

            // Never downgrade an already-succeeded payment request
            if existing.status == "succeeded" {
                let final_receipt = if !receipt.is_empty() && existing.provider_receipt.is_empty() {
                    receipt
                } else {
                    existing.provider_receipt.clone()
                };
                tx.execute(
                    "UPDATE payment_requests
                     SET provider_receipt = ?1, callback_payload_json = ?2, updated_at = ?3
                     WHERE id = ?4",
                    params![final_receipt, cb_json, now, req_id],
                )?;
                tx.commit()?;
                return fetch_payment_request_by_id(conn, &req_id)?
                    .ok_or_else(|| AppError::internal("Failed to reload payment request"));
            }

            let mut ledger_tx_id = existing.ledger_transaction_id.clone();

            if status == "succeeded" && existing.auto_reconcile && ledger_tx_id.is_none() {
                let account = normalize_account(&existing.target_account)
                    .unwrap_or_else(|_| "Mpesa".to_string());
                let payment_method = match existing.provider.as_str() {
                    "mpesa" => "mobile_money",
                    _ if account == "Mpesa" => "mobile_money",
                    _ => "card",
                };
                let mpesa_code = if existing.provider == "mpesa" || account == "Mpesa" {
                    receipt.clone()
                } else {
                    String::new()
                };
                let ref_str = if !receipt.is_empty() {
                    receipt.clone()
                } else {
                    existing.reference.clone()
                };
                let notes = format!(
                    "Auto-reconciled via {} ({}{})",
                    provider_descriptor(&existing.provider)
                        .map(|d| d.name)
                        .unwrap_or(&existing.provider),
                    existing.reference,
                    if existing.simulated {
                        " · Sandbox Sim"
                    } else {
                        ""
                    }
                );

                if existing.source_type == "invoice"
                    && let Some(inv_id) = existing.source_id.as_deref()
                {
                    if let Some(tx_id) = invoices::settle_invoice_from_gateway(
                        &tx,
                        inv_id,
                        &today,
                        &account,
                        payment_method,
                        &mpesa_code,
                        &ref_str,
                        &notes,
                        user_id.as_deref(),
                    )? {
                        ledger_tx_id = Some(tx_id);
                    }
                } else {
                    let new_tx_id = Uuid::new_v4().to_string();
                    let desc_text = if existing.description.is_empty() {
                        format!(
                            "Customer payment via {} ({})",
                            existing.provider.to_uppercase(),
                            existing.customer_name
                        )
                    } else if !existing.customer_name.is_empty()
                        && !existing.description.contains(&existing.customer_name)
                    {
                        format!("{} — {}", existing.description, existing.customer_name)
                    } else {
                        existing.description.clone()
                    };
                    tx.execute(
                        "INSERT INTO transactions (
                            id, kind, category, description, amount_cents, tx_date,
                            payment_method, account, module, mpesa_code, reference,
                            contact_id, invoice_id, tax_deductible, notes,
                            created_by, created_at, updated_at
                         ) VALUES (
                            ?1, 'income', 'Customer Payment', ?2, ?3, ?4,
                            ?5, ?6, 'general', ?7, ?8,
                            ?9, NULL, 0, ?10,
                            ?11, ?12, ?12
                         )",
                        params![
                            new_tx_id,
                            desc_text,
                            existing.amount_cents,
                            today,
                            payment_method,
                            account,
                            mpesa_code,
                            ref_str,
                            existing.contact_id,
                            notes,
                            user_id,
                            now
                        ],
                    )?;
                    ledger_tx_id = Some(new_tx_id);
                }
            }

            let completed_at = if matches!(
                status.as_str(),
                "succeeded" | "failed" | "cancelled" | "expired"
            ) {
                Some(now.clone())
            } else {
                None
            };

            let final_receipt = if !receipt.is_empty() {
                receipt
            } else {
                existing.provider_receipt
            };

            tx.execute(
                "UPDATE payment_requests
                 SET status = ?1,
                     provider_receipt = ?2,
                     failure_reason = ?3,
                     ledger_transaction_id = ?4,
                     callback_payload_json = ?5,
                     updated_at = ?6,
                     completed_at = COALESCE(?7, completed_at)
                 WHERE id = ?8",
                params![
                    status,
                    final_receipt,
                    if status == "succeeded" {
                        ""
                    } else {
                        &failure_reason
                    },
                    ledger_tx_id,
                    cb_json,
                    now,
                    completed_at,
                    req_id
                ],
            )?;

            tx.commit()?;
            fetch_payment_request_by_id(conn, &req_id)?
                .ok_or_else(|| AppError::internal("Failed to reload updated payment request"))
        })
        .await
}

// =============================================================================
// External Gateway HTTP Clients (Real APIs)
// =============================================================================

struct DispatchOutput {
    provider_request_id: String,
    provider_merchant_id: String,
    checkout_url: String,
    customer_message: String,
    raw_response: Value,
}

struct StatusCheckOutput {
    status: String,
    receipt: String,
    message: String,
    raw_payload: Value,
}

fn simulate_gateway_dispatch(
    provider: &str,
    flow: &str,
    reference: &str,
    phone: &str,
) -> DispatchOutput {
    let short_hex = Uuid::new_v4().simple().to_string()[..10].to_uppercase();
    match (provider, flow) {
        ("mpesa", _) => {
            let checkout_id = format!("ws_CO_SIM_{short_hex}");
            let merchant_id = format!("SIM_MR_{short_hex}");
            DispatchOutput {
                provider_request_id: checkout_id.clone(),
                provider_merchant_id: merchant_id.clone(),
                checkout_url: String::new(),
                customer_message: format!(
                    "[Sandbox Simulator] STK Push prompt sent to {phone}. Use 'Simulate PIN Approved' to test callback confirmation."
                ),
                raw_response: json!({
                    "simulated": true,
                    "MerchantRequestID": merchant_id,
                    "CheckoutRequestID": checkout_id,
                    "ResponseCode": "0",
                    "ResponseDescription": "Success. Request accepted for processing (Local Sandbox Simulator)",
                    "CustomerMessage": "Success. Request accepted for processing"
                }),
            }
        }
        ("paystack", "stk_push") => DispatchOutput {
            provider_request_id: reference.to_string(),
            provider_merchant_id: String::new(),
            checkout_url: String::new(),
            customer_message: format!(
                "[Sandbox Simulator] Paystack Mobile Money prompt sent to {phone}."
            ),
            raw_response: json!({
                "simulated": true,
                "status": true,
                "data": { "reference": reference, "status": "pay_offline" }
            }),
        },
        _ => {
            let url = format!("https://sandbox.bizzy.local/checkout/{provider}/{reference}");
            DispatchOutput {
                provider_request_id: format!("SIM_{}_{short_hex}", provider.to_uppercase()),
                provider_merchant_id: String::new(),
                checkout_url: url.clone(),
                customer_message: format!(
                    "[Sandbox Simulator] {} checkout link generated. Use 'Simulate Paid' to test reconciliation.",
                    provider
                ),
                raw_response: json!({
                    "simulated": true,
                    "reference": reference,
                    "checkout_url": url
                }),
            }
        }
    }
}

async fn run_provider_connection_test(
    http: &reqwest::Client,
    integ: &StoredIntegration,
) -> AppResult<String> {
    match integ.provider.as_str() {
        "mpesa" => {
            let _token = mpesa_fetch_token(http, integ).await?;
            let shortcode = pub_str(&integ.public_config, "shortcode");
            let passkey_ok = !secret_str(&integ.secrets, "passkey").is_empty();
            Ok(format!(
                "Daraja OAuth authenticated ({} environment). Shortcode: {}, Passkey: {}.",
                integ.environment,
                if shortcode.is_empty() {
                    "not set"
                } else {
                    &shortcode
                },
                if passkey_ok { "configured" } else { "missing" }
            ))
        }
        "paystack" => {
            let secret = secret_str(&integ.secrets, "secret_key");
            if secret.is_empty() {
                return Err(AppError::bad_request("Paystack Secret Key is required."));
            }
            let resp = http
                .get("https://api.paystack.co/balance")
                .bearer_auth(&secret)
                .send()
                .await
                .map_err(|e| AppError::bad_request(format!("Paystack network error: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            if !status.is_success() || body.get("status").and_then(Value::as_bool) != Some(true) {
                let msg = body
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("Authentication rejected");
                return Err(AppError::bad_request(format!(
                    "Paystack API error ({status}): {msg}"
                )));
            }
            Ok(format!(
                "Connected to Paystack API ({} mode).",
                integ.environment
            ))
        }
        "flutterwave" => {
            let secret = secret_str(&integ.secrets, "secret_key");
            if secret.is_empty() {
                return Err(AppError::bad_request("Flutterwave Secret Key is required."));
            }
            let resp = http
                .get("https://api.flutterwave.com/v3/balances")
                .bearer_auth(&secret)
                .send()
                .await
                .map_err(|e| AppError::bad_request(format!("Flutterwave network error: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            if !status.is_success() || body.get("status").and_then(Value::as_str) != Some("success")
            {
                let msg = body
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("Authentication rejected");
                return Err(AppError::bad_request(format!(
                    "Flutterwave API error ({status}): {msg}"
                )));
            }
            Ok(format!(
                "Connected to Flutterwave v3 API ({} mode).",
                integ.environment
            ))
        }
        "stripe" => {
            let secret = secret_str(&integ.secrets, "secret_key");
            if secret.is_empty() {
                return Err(AppError::bad_request("Stripe Secret Key is required."));
            }
            let resp = http
                .get("https://api.stripe.com/v1/balance")
                .bearer_auth(&secret)
                .send()
                .await
                .map_err(|e| AppError::bad_request(format!("Stripe network error: {e}")))?;
            let status = resp.status();
            let body: Value = resp.json().await.unwrap_or(Value::Null);
            if !status.is_success() {
                let msg = body
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .unwrap_or("Authentication rejected");
                return Err(AppError::bad_request(format!(
                    "Stripe API error ({status}): {msg}"
                )));
            }
            let live_flag = body
                .get("livemode")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            Ok(format!(
                "Connected to Stripe API ({}).",
                if live_flag { "Live key" } else { "Test key" }
            ))
        }
        "pesapal" => {
            let _token = pesapal_fetch_token(http, integ).await?;
            Ok(format!(
                "Authenticated with Pesapal v3 API ({} environment).",
                integ.environment
            ))
        }
        other => Err(AppError::bad_request(format!(
            "Unsupported provider '{other}'."
        ))),
    }
}

async fn dispatch_live_gateway_request(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    flow: &str,
    reference: &str,
    normalized_phone: &str,
) -> AppResult<DispatchOutput> {
    match ctx.integration.provider.as_str() {
        "mpesa" => dispatch_mpesa_stk_push(http, ctx, normalized_phone).await,
        "paystack" => {
            if flow == "stk_push" {
                dispatch_paystack_mobile_money(http, ctx, reference, normalized_phone).await
            } else {
                dispatch_paystack_checkout(http, ctx, reference).await
            }
        }
        "flutterwave" => dispatch_flutterwave_checkout(http, ctx, reference).await,
        "stripe" => dispatch_stripe_checkout(http, ctx, reference).await,
        "pesapal" => dispatch_pesapal_checkout(http, ctx, reference).await,
        other => Err(AppError::bad_request(format!(
            "Unsupported payment provider '{other}'."
        ))),
    }
}

async fn query_live_gateway_status(
    http: &reqwest::Client,
    integ: &StoredIntegration,
    req: &PaymentRequestRecord,
) -> AppResult<StatusCheckOutput> {
    match integ.provider.as_str() {
        "mpesa" => query_mpesa_stk_status(http, integ, req).await,
        "paystack" => query_paystack_status(http, integ, req).await,
        "flutterwave" => query_flutterwave_status(http, integ, req).await,
        "stripe" => query_stripe_status(http, integ, req).await,
        "pesapal" => query_pesapal_status(http, integ, req).await,
        other => Err(AppError::bad_request(format!(
            "Unsupported provider '{other}'."
        ))),
    }
}

// --- 1. M-Pesa (Safaricom Daraja) ---

fn mpesa_base_url(env: &str) -> &'static str {
    if env == "live" {
        "https://api.safaricom.co.ke"
    } else {
        "https://sandbox.safaricom.co.ke"
    }
}

fn mpesa_eat_timestamp() -> String {
    (Utc::now() + Duration::hours(3))
        .format("%Y%m%d%H%M%S")
        .to_string()
}

async fn mpesa_fetch_token(http: &reqwest::Client, integ: &StoredIntegration) -> AppResult<String> {
    let key = secret_str(&integ.secrets, "consumer_key");
    let secret = secret_str(&integ.secrets, "consumer_secret");
    if key.is_empty() || secret.is_empty() {
        return Err(AppError::bad_request(
            "M-Pesa Consumer Key and Consumer Secret are required.",
        ));
    }
    let basic = BASE64.encode(format!("{key}:{secret}"));
    let url = format!(
        "{}/oauth/v1/generate?grant_type=client_credentials",
        mpesa_base_url(&integ.environment)
    );
    let resp = http
        .get(&url)
        .header("Authorization", format!("Basic {basic}"))
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("M-Pesa Daraja network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    if !status.is_success() {
        let msg = body
            .get("errorMessage")
            .and_then(Value::as_str)
            .unwrap_or("OAuth authentication failed");
        return Err(AppError::bad_request(format!(
            "M-Pesa OAuth error ({status}): {msg}"
        )));
    }
    body.get("access_token")
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::bad_request("M-Pesa OAuth response did not include access_token."))
}

async fn dispatch_mpesa_stk_push(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    normalized_phone: &str,
) -> AppResult<DispatchOutput> {
    let integ = &ctx.integration;
    let shortcode = pub_str(&integ.public_config, "shortcode");
    let party_b = {
        let pb = pub_str(&integ.public_config, "party_b");
        if pb.is_empty() { shortcode.clone() } else { pb }
    };
    let passkey = secret_str(&integ.secrets, "passkey");
    let tx_type = {
        let t = pub_str(&integ.public_config, "transaction_type");
        if t.is_empty() {
            "CustomerPayBillOnline".to_string()
        } else {
            t
        }
    };
    let mut callback_url = pub_str(&integ.public_config, "callback_url");
    if shortcode.is_empty() || passkey.is_empty() {
        return Err(AppError::bad_request(
            "M-Pesa Business Shortcode and Passkey must be configured in Settings.",
        ));
    }
    if callback_url.is_empty() {
        return Err(AppError::bad_request(
            "M-Pesa Callback URL is required for live/sandbox Daraja STK Push (or enable Local Sandbox Simulator to test offline).",
        ));
    }
    let wh_secret = secret_str(&integ.secrets, "webhook_secret");
    if !wh_secret.is_empty() && !callback_url.contains("token=") {
        let sep = if callback_url.contains('?') { '&' } else { '?' };
        callback_url = format!("{callback_url}{sep}token={wh_secret}");
    }

    let token = mpesa_fetch_token(http, integ).await?;
    let timestamp = mpesa_eat_timestamp();
    let password = BASE64.encode(format!("{shortcode}{passkey}{timestamp}"));
    let amount_kes = ((ctx.amount_cents as f64) / 100.0).round().max(1.0) as i64;
    let account_ref: String = ctx
        .account_reference
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(12)
        .collect();
    let account_ref = if account_ref.is_empty() {
        "BIZZY".to_string()
    } else {
        account_ref
    };
    let tx_desc: String = ctx.description.chars().take(13).collect();
    let tx_desc = if tx_desc.trim().is_empty() {
        "Payment".to_string()
    } else {
        tx_desc
    };

    let url = format!(
        "{}/mpesa/stkpush/v1/processrequest",
        mpesa_base_url(&integ.environment)
    );
    let payload = json!({
        "BusinessShortCode": shortcode,
        "Password": password,
        "Timestamp": timestamp,
        "TransactionType": tx_type,
        "Amount": amount_kes,
        "PartyA": normalized_phone,
        "PartyB": party_b,
        "PhoneNumber": normalized_phone,
        "CallBackURL": callback_url,
        "AccountReference": account_ref,
        "TransactionDesc": tx_desc
    });

    let resp = http
        .post(&url)
        .bearer_auth(&token)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("M-Pesa STK Push network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if !status.is_success() || body.get("ResponseCode").and_then(Value::as_str) != Some("0") {
        let msg = body
            .get("errorMessage")
            .or_else(|| body.get("ResponseDescription"))
            .and_then(Value::as_str)
            .unwrap_or("Daraja rejected the STK Push request");
        return Err(AppError::bad_request(format!(
            "M-Pesa STK Push failed ({status}): {msg}"
        )));
    }

    let checkout_id = body
        .get("CheckoutRequestID")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let merchant_id = body
        .get("MerchantRequestID")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let customer_msg = body
        .get("CustomerMessage")
        .and_then(Value::as_str)
        .unwrap_or("STK Push prompt sent to customer phone.")
        .to_string();

    Ok(DispatchOutput {
        provider_request_id: checkout_id,
        provider_merchant_id: merchant_id,
        checkout_url: String::new(),
        customer_message: customer_msg,
        raw_response: body,
    })
}

async fn query_mpesa_stk_status(
    http: &reqwest::Client,
    integ: &StoredIntegration,
    req: &PaymentRequestRecord,
) -> AppResult<StatusCheckOutput> {
    if req.provider_request_id.is_empty() {
        return Err(AppError::bad_request(
            "Missing Daraja CheckoutRequestID for status query.",
        ));
    }
    let shortcode = pub_str(&integ.public_config, "shortcode");
    let passkey = secret_str(&integ.secrets, "passkey");
    let token = mpesa_fetch_token(http, integ).await?;
    let timestamp = mpesa_eat_timestamp();
    let password = BASE64.encode(format!("{shortcode}{passkey}{timestamp}"));

    let url = format!(
        "{}/mpesa/stkpushquery/v1/query",
        mpesa_base_url(&integ.environment)
    );
    let resp = http
        .post(&url)
        .bearer_auth(&token)
        .json(&json!({
            "BusinessShortCode": shortcode,
            "Password": password,
            "Timestamp": timestamp,
            "CheckoutRequestID": req.provider_request_id
        }))
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("M-Pesa STK Query network error: {e}")))?;
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if body.get("errorCode").and_then(Value::as_str) == Some("500.001.1001") {
        return Ok(StatusCheckOutput {
            status: "processing".to_string(),
            receipt: String::new(),
            message: "STK Push is still being processed on the customer's phone.".to_string(),
            raw_payload: body,
        });
    }

    let result_code = body
        .get("ResultCode")
        .and_then(|v| {
            v.as_str()
                .map(ToString::to_string)
                .or_else(|| v.as_i64().map(|n| n.to_string()))
        })
        .unwrap_or_default();
    let result_desc = body
        .get("ResultDesc")
        .or_else(|| body.get("errorMessage"))
        .and_then(Value::as_str)
        .unwrap_or("Status checked.")
        .to_string();

    let status = match result_code.as_str() {
        "0" => "succeeded",
        "1032" => "cancelled",
        "1037" => "expired",
        "" => "pending",
        _ => "failed",
    };

    Ok(StatusCheckOutput {
        status: status.to_string(),
        receipt: req.provider_receipt.clone(),
        message: result_desc,
        raw_payload: body,
    })
}

// --- 2. Paystack ---

async fn dispatch_paystack_checkout(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    reference: &str,
) -> AppResult<DispatchOutput> {
    let secret = secret_str(&ctx.integration.secrets, "secret_key");
    let callback_url = pub_str(&ctx.integration.public_config, "callback_url");
    let channels = ctx
        .integration
        .public_config
        .get("channels")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| {
            vec![
                json!("card"),
                json!("mobile_money"),
                json!("bank"),
                json!("ussd"),
                json!("bank_transfer"),
            ]
        });

    let mut req_body = json!({
        "email": ctx.customer_email,
        "amount": ctx.amount_cents,
        "currency": ctx.currency_code,
        "reference": reference,
        "channels": channels,
        "metadata": {
            "bizzy_reference": reference,
            "customer_name": ctx.customer_name,
            "description": ctx.description,
            "source_type": ctx.source_type,
            "source_id": ctx.source_id
        }
    });
    if !callback_url.is_empty() {
        req_body["callback_url"] = json!(callback_url);
    }

    let resp = http
        .post("https://api.paystack.co/transaction/initialize")
        .bearer_auth(&secret)
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Paystack network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if !status.is_success() || body.get("status").and_then(Value::as_bool) != Some(true) {
        let msg = body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Paystack initialization failed");
        return Err(AppError::bad_request(format!(
            "Paystack error ({status}): {msg}"
        )));
    }

    let auth_url = body
        .pointer("/data/authorization_url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let access_code = body
        .pointer("/data/access_code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    Ok(DispatchOutput {
        provider_request_id: reference.to_string(),
        provider_merchant_id: access_code,
        checkout_url: auth_url,
        customer_message: "Paystack checkout link ready. Share it with the customer to pay."
            .to_string(),
        raw_response: body,
    })
}

async fn dispatch_paystack_mobile_money(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    reference: &str,
    normalized_phone: &str,
) -> AppResult<DispatchOutput> {
    let secret = secret_str(&ctx.integration.secrets, "secret_key");
    let phone_plus = if normalized_phone.starts_with('+') {
        normalized_phone.to_string()
    } else {
        format!("+{normalized_phone}")
    };
    let req_body = json!({
        "email": ctx.customer_email,
        "amount": ctx.amount_cents,
        "currency": ctx.currency_code,
        "reference": reference,
        "mobile_money": {
            "phone": phone_plus,
            "provider": "mpesa"
        },
        "metadata": {
            "bizzy_reference": reference,
            "customer_name": ctx.customer_name,
            "description": ctx.description
        }
    });

    let resp = http
        .post("https://api.paystack.co/charge")
        .bearer_auth(&secret)
        .json(&req_body)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Paystack Charge network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if !status.is_success() || body.get("status").and_then(Value::as_bool) != Some(true) {
        let msg = body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Paystack mobile money charge failed");
        return Err(AppError::bad_request(format!(
            "Paystack Mobile Money error ({status}): {msg}"
        )));
    }

    let display_text = body
        .pointer("/data/display_text")
        .and_then(Value::as_str)
        .unwrap_or("Mobile money payment prompt sent via Paystack.")
        .to_string();

    Ok(DispatchOutput {
        provider_request_id: reference.to_string(),
        provider_merchant_id: String::new(),
        checkout_url: String::new(),
        customer_message: display_text,
        raw_response: body,
    })
}

async fn query_paystack_status(
    http: &reqwest::Client,
    integ: &StoredIntegration,
    req: &PaymentRequestRecord,
) -> AppResult<StatusCheckOutput> {
    let secret = secret_str(&integ.secrets, "secret_key");
    let url = format!(
        "https://api.paystack.co/transaction/verify/{}",
        req.reference
    );
    let resp = http
        .get(&url)
        .bearer_auth(&secret)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Paystack verify error: {e}")))?;
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let ps_status = body
        .pointer("/data/status")
        .and_then(Value::as_str)
        .unwrap_or("pending")
        .to_lowercase();
    let receipt = body
        .pointer("/data/receipt_number")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| body.pointer("/data/reference").and_then(Value::as_str))
        .unwrap_or("")
        .to_string();
    let gw_msg = body
        .pointer("/data/gateway_response")
        .and_then(Value::as_str)
        .or_else(|| body.get("message").and_then(Value::as_str))
        .unwrap_or("Paystack status checked.")
        .to_string();

    let status = match ps_status.as_str() {
        "success" => "succeeded",
        "failed" | "reversed" => "failed",
        "abandoned" => "cancelled",
        "ongoing" | "processing" | "queued" => "processing",
        _ => "pending",
    };

    Ok(StatusCheckOutput {
        status: status.to_string(),
        receipt,
        message: gw_msg,
        raw_payload: body,
    })
}

// --- 3. Flutterwave ---

async fn dispatch_flutterwave_checkout(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    reference: &str,
) -> AppResult<DispatchOutput> {
    let secret = secret_str(&ctx.integration.secrets, "secret_key");
    let redirect_url = {
        let u = pub_str(&ctx.integration.public_config, "redirect_url");
        if u.is_empty() {
            "https://example.com/payment-complete".to_string()
        } else {
            u
        }
    };
    let payment_options = {
        let po = pub_str(&ctx.integration.public_config, "payment_options");
        if po.is_empty() {
            "card,mpesa,mobilemoneykenya,ussd,banktransfer".to_string()
        } else {
            po
        }
    };

    let amount_major = (ctx.amount_cents as f64) / 100.0;
    let payload = json!({
        "tx_ref": reference,
        "amount": amount_major,
        "currency": ctx.currency_code,
        "redirect_url": redirect_url,
        "payment_options": payment_options,
        "customer": {
            "email": ctx.customer_email,
            "phonenumber": ctx.customer_phone,
            "name": if ctx.customer_name.is_empty() { "Customer" } else { &ctx.customer_name }
        },
        "customizations": {
            "title": ctx.company_name,
            "description": ctx.description
        },
        "meta": {
            "bizzy_reference": reference
        }
    });

    let resp = http
        .post("https://api.flutterwave.com/v3/payments")
        .bearer_auth(&secret)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Flutterwave network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if !status.is_success() || body.get("status").and_then(Value::as_str) != Some("success") {
        let msg = body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Flutterwave checkout initialization failed");
        return Err(AppError::bad_request(format!(
            "Flutterwave error ({status}): {msg}"
        )));
    }

    let link = body
        .pointer("/data/link")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    Ok(DispatchOutput {
        provider_request_id: reference.to_string(),
        provider_merchant_id: String::new(),
        checkout_url: link,
        customer_message: "Flutterwave payment link generated.".to_string(),
        raw_response: body,
    })
}

async fn query_flutterwave_status(
    http: &reqwest::Client,
    integ: &StoredIntegration,
    req: &PaymentRequestRecord,
) -> AppResult<StatusCheckOutput> {
    let secret = secret_str(&integ.secrets, "secret_key");
    let url = format!(
        "https://api.flutterwave.com/v3/transactions/verify_by_reference?tx_ref={}",
        req.reference
    );
    let resp = http
        .get(&url)
        .bearer_auth(&secret)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Flutterwave verify error: {e}")))?;
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let tx_status = body
        .pointer("/data/status")
        .and_then(Value::as_str)
        .unwrap_or("pending")
        .to_lowercase();
    let receipt = body
        .pointer("/data/flw_ref")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let msg = body
        .pointer("/data/processor_response")
        .or_else(|| body.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("Flutterwave status checked.")
        .to_string();

    let status = match tx_status.as_str() {
        "successful" | "completed" => "succeeded",
        "failed" => "failed",
        "cancelled" => "cancelled",
        _ => "pending",
    };

    Ok(StatusCheckOutput {
        status: status.to_string(),
        receipt,
        message: msg,
        raw_payload: body,
    })
}

// --- 4. Stripe ---

async fn dispatch_stripe_checkout(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    reference: &str,
) -> AppResult<DispatchOutput> {
    let secret = secret_str(&ctx.integration.secrets, "secret_key");
    let success_url = {
        let u = pub_str(&ctx.integration.public_config, "success_url");
        if u.is_empty() {
            "https://example.com/payment-success".to_string()
        } else {
            u
        }
    };
    let cancel_url = {
        let u = pub_str(&ctx.integration.public_config, "cancel_url");
        if u.is_empty() {
            "https://example.com/payment-cancelled".to_string()
        } else {
            u
        }
    };

    let currency_lower = ctx.currency_code.to_lowercase();
    let amount_str = ctx.amount_cents.to_string();
    let mut form_fields: Vec<(&str, String)> = vec![
        ("mode", "payment".to_string()),
        ("success_url", success_url),
        ("cancel_url", cancel_url),
        ("client_reference_id", reference.to_string()),
        ("line_items[0][price_data][currency]", currency_lower),
        ("line_items[0][price_data][unit_amount]", amount_str),
        (
            "line_items[0][price_data][product_data][name]",
            ctx.description.clone(),
        ),
        ("line_items[0][quantity]", "1".to_string()),
        ("metadata[bizzy_reference]", reference.to_string()),
    ];
    if !ctx.customer_email.is_empty() {
        form_fields.push(("customer_email", ctx.customer_email.clone()));
    }

    let resp = http
        .post("https://api.stripe.com/v1/checkout/sessions")
        .bearer_auth(&secret)
        .form(&form_fields)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Stripe network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);

    if !status.is_success() {
        let msg = body
            .pointer("/error/message")
            .and_then(Value::as_str)
            .unwrap_or("Stripe Checkout session creation failed");
        return Err(AppError::bad_request(format!(
            "Stripe error ({status}): {msg}"
        )));
    }

    let session_id = body
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let url = body
        .get("url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    Ok(DispatchOutput {
        provider_request_id: session_id,
        provider_merchant_id: String::new(),
        checkout_url: url,
        customer_message: "Stripe Checkout link created.".to_string(),
        raw_response: body,
    })
}

async fn query_stripe_status(
    http: &reqwest::Client,
    integ: &StoredIntegration,
    req: &PaymentRequestRecord,
) -> AppResult<StatusCheckOutput> {
    let secret = secret_str(&integ.secrets, "secret_key");
    let url = format!(
        "https://api.stripe.com/v1/checkout/sessions/{}",
        req.provider_request_id
    );
    let resp = http
        .get(&url)
        .bearer_auth(&secret)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Stripe retrieve error: {e}")))?;
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let pay_status = body
        .get("payment_status")
        .and_then(Value::as_str)
        .unwrap_or("unpaid");
    let session_status = body.get("status").and_then(Value::as_str).unwrap_or("open");
    let receipt = body
        .get("payment_intent")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    let status = if pay_status == "paid" {
        "succeeded"
    } else if session_status == "expired" {
        "expired"
    } else {
        "pending"
    };

    Ok(StatusCheckOutput {
        status: status.to_string(),
        receipt,
        message: format!("Stripe session is {session_status} (payment: {pay_status})."),
        raw_payload: body,
    })
}

// --- 5. Pesapal (v3 API) ---

fn pesapal_base_url(env: &str) -> &'static str {
    if env == "live" {
        "https://pay.pesapal.com/v3"
    } else {
        "https://cybqa.pesapal.com/pesapalv3"
    }
}

async fn pesapal_fetch_token(
    http: &reqwest::Client,
    integ: &StoredIntegration,
) -> AppResult<String> {
    let consumer_key = secret_str(&integ.secrets, "consumer_key");
    let consumer_secret = secret_str(&integ.secrets, "consumer_secret");
    if consumer_key.is_empty() || consumer_secret.is_empty() {
        return Err(AppError::bad_request(
            "Pesapal Consumer Key and Consumer Secret are required.",
        ));
    }
    let url = format!(
        "{}/api/Auth/RequestToken",
        pesapal_base_url(&integ.environment)
    );
    let resp = http
        .post(&url)
        .json(&json!({
            "consumer_key": consumer_key,
            "consumer_secret": consumer_secret
        }))
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Pesapal network error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let token = body
        .get("token")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if !status.is_success() || token.is_empty() {
        let msg = body
            .pointer("/error/message")
            .or_else(|| body.get("message"))
            .and_then(Value::as_str)
            .unwrap_or("Pesapal authentication failed");
        return Err(AppError::bad_request(format!(
            "Pesapal auth error ({status}): {msg}"
        )));
    }
    Ok(token)
}

async fn dispatch_pesapal_checkout(
    http: &reqwest::Client,
    ctx: &ResolvedCollectContext,
    reference: &str,
) -> AppResult<DispatchOutput> {
    let integ = &ctx.integration;
    let token = pesapal_fetch_token(http, integ).await?;
    let base = pesapal_base_url(&integ.environment);
    let callback_url = pub_str(&integ.public_config, "callback_url");
    if callback_url.is_empty() {
        return Err(AppError::bad_request(
            "Pesapal Callback URL is required in Settings (or enable Local Sandbox Simulator).",
        ));
    }

    let mut ipn_id = pub_str(&integ.public_config, "ipn_id");
    if ipn_id.is_empty() {
        let ipn_url = {
            let custom = pub_str(&integ.public_config, "ipn_url");
            if custom.is_empty() {
                callback_url.clone()
            } else {
                custom
            }
        };
        let ipn_resp = http
            .post(format!("{base}/api/URLSetup/RegisterIPN"))
            .bearer_auth(&token)
            .json(&json!({
                "url": ipn_url,
                "ipn_notification_type": "GET"
            }))
            .send()
            .await
            .map_err(|e| AppError::bad_request(format!("Pesapal RegisterIPN error: {e}")))?;
        let ipn_body: Value = ipn_resp.json().await.unwrap_or(Value::Null);
        ipn_id = ipn_body
            .get("ipn_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
    }

    let amount_major = (ctx.amount_cents as f64) / 100.0;
    let payload = json!({
        "id": reference,
        "currency": ctx.currency_code,
        "amount": amount_major,
        "description": ctx.description.chars().take(100).collect::<String>(),
        "callback_url": callback_url,
        "notification_id": ipn_id,
        "billing_address": {
            "email_address": ctx.customer_email,
            "phone_number": ctx.customer_phone,
            "first_name": if ctx.customer_name.is_empty() { "Customer" } else { &ctx.customer_name }
        }
    });

    let resp = http
        .post(format!("{base}/api/Transactions/SubmitOrderRequest"))
        .bearer_auth(&token)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Pesapal SubmitOrder error: {e}")))?;
    let status = resp.status();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let redirect_url = body
        .get("redirect_url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if !status.is_success() || redirect_url.is_empty() {
        let msg = body
            .pointer("/error/message")
            .or_else(|| body.get("message"))
            .and_then(Value::as_str)
            .unwrap_or("Pesapal order submission failed");
        return Err(AppError::bad_request(format!(
            "Pesapal error ({status}): {msg}"
        )));
    }

    let tracking_id = body
        .get("order_tracking_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    Ok(DispatchOutput {
        provider_request_id: tracking_id,
        provider_merchant_id: String::new(),
        checkout_url: redirect_url,
        customer_message: "Pesapal payment link generated.".to_string(),
        raw_response: body,
    })
}

async fn query_pesapal_status(
    http: &reqwest::Client,
    integ: &StoredIntegration,
    req: &PaymentRequestRecord,
) -> AppResult<StatusCheckOutput> {
    let token = pesapal_fetch_token(http, integ).await?;
    let url = format!(
        "{}/api/Transactions/GetTransactionStatus?orderTrackingId={}",
        pesapal_base_url(&integ.environment),
        req.provider_request_id
    );
    let resp = http
        .get(&url)
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|e| AppError::bad_request(format!("Pesapal status query error: {e}")))?;
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let status_code = body.get("status_code").and_then(Value::as_i64).unwrap_or(0);
    let receipt = body
        .get("confirmation_code")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let msg = body
        .get("payment_status_description")
        .or_else(|| body.get("description"))
        .and_then(Value::as_str)
        .unwrap_or("Pesapal status checked.")
        .to_string();

    let status = match status_code {
        1 => "succeeded",
        2 => "failed",
        3 => "cancelled",
        _ => "pending",
    };

    Ok(StatusCheckOutput {
        status: status.to_string(),
        receipt,
        message: msg,
        raw_payload: body,
    })
}

// =============================================================================
// DB & Security Helpers
// =============================================================================

fn default_public_config(provider: &str) -> Map<String, Value> {
    let val = match provider {
        "mpesa" => json!({
            "shortcode": "",
            "party_b": "",
            "transaction_type": "CustomerPayBillOnline",
            "callback_url": "",
            "account_reference_prefix": "BIZZY",
            "settlement_account": "Mpesa"
        }),
        "paystack" => json!({
            "public_key": "",
            "callback_url": "",
            "channels": ["card", "mobile_money", "bank", "ussd", "bank_transfer"],
            "currency_override": "",
            "settlement_account": "Bank"
        }),
        "flutterwave" => json!({
            "public_key": "",
            "redirect_url": "",
            "payment_options": "card,mpesa,mobilemoneykenya,ussd,banktransfer",
            "currency_override": "",
            "settlement_account": "Bank"
        }),
        "stripe" => json!({
            "publishable_key": "",
            "success_url": "",
            "cancel_url": "",
            "currency_override": "",
            "settlement_account": "Bank"
        }),
        "pesapal" => json!({
            "ipn_id": "",
            "ipn_url": "",
            "callback_url": "",
            "currency_override": "",
            "settlement_account": "Bank"
        }),
        _ => json!({}),
    };
    val.as_object().cloned().unwrap_or_default()
}

fn validate_public_config(provider: &str, cfg: &mut Map<String, Value>) -> AppResult<()> {
    if let Some(acc) = cfg.get("settlement_account").and_then(Value::as_str)
        && !acc.trim().is_empty()
    {
        let norm = normalize_account(acc)?;
        cfg.insert("settlement_account".to_string(), Value::String(norm));
    }
    if provider == "mpesa"
        && let Some(tt) = cfg.get("transaction_type").and_then(Value::as_str)
        && !matches!(tt, "CustomerPayBillOnline" | "CustomerBuyGoodsOnline")
    {
        return Err(AppError::bad_request(
            "M-Pesa transaction_type must be 'CustomerPayBillOnline' or 'CustomerBuyGoodsOnline'.",
        ));
    }
    Ok(())
}

fn load_integration(conn: &Connection, provider: &str) -> AppResult<StoredIntegration> {
    let _desc = provider_descriptor(provider)?;
    let row = conn
        .query_row(
            "SELECT provider, enabled, environment, simulate_locally,
                    public_config_json, secrets_json,
                    last_tested_at, last_test_status, last_test_message, updated_at
             FROM payment_integrations
             WHERE provider = ?1",
            params![provider],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)? != 0,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)? != 0,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, Option<String>>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                ))
            },
        )
        .optional()?;

    let mut public_config = default_public_config(provider);
    if let Some((
        prov,
        enabled,
        environment,
        simulate_locally,
        pub_raw,
        sec_raw,
        last_tested_at,
        last_test_status,
        last_test_message,
        updated_at,
    )) = row
    {
        if let Ok(Value::Object(saved_pub)) = serde_json::from_str::<Value>(&pub_raw) {
            for (k, v) in saved_pub {
                public_config.insert(k, v);
            }
        }
        let secrets = serde_json::from_str::<Value>(&sec_raw)
            .ok()
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        Ok(StoredIntegration {
            provider: prov,
            enabled,
            environment,
            simulate_locally,
            public_config,
            secrets,
            last_tested_at,
            last_test_status,
            last_test_message,
            updated_at,
        })
    } else {
        Ok(StoredIntegration {
            provider: provider.to_string(),
            enabled: false,
            environment: "sandbox".to_string(),
            simulate_locally: false,
            public_config,
            secrets: Map::new(),
            last_tested_at: None,
            last_test_status: String::new(),
            last_test_message: String::new(),
            updated_at: String::new(),
        })
    }
}

fn is_provider_configured(integ: &StoredIntegration) -> bool {
    if integ.simulate_locally && integ.environment == "sandbox" {
        return true;
    }
    match integ.provider.as_str() {
        "mpesa" => {
            !secret_str(&integ.secrets, "consumer_key").is_empty()
                && !secret_str(&integ.secrets, "consumer_secret").is_empty()
                && !secret_str(&integ.secrets, "passkey").is_empty()
                && !pub_str(&integ.public_config, "shortcode").is_empty()
        }
        "paystack" | "flutterwave" | "stripe" => {
            !secret_str(&integ.secrets, "secret_key").is_empty()
        }
        "pesapal" => {
            !secret_str(&integ.secrets, "consumer_key").is_empty()
                && !secret_str(&integ.secrets, "consumer_secret").is_empty()
        }
        _ => false,
    }
}

fn to_public_summary(integ: &StoredIntegration) -> AppResult<PublicProviderSummary> {
    let desc = provider_descriptor(&integ.provider)?;
    let configured = is_provider_configured(integ);
    let settlement = {
        let s = pub_str(&integ.public_config, "settlement_account");
        if s.is_empty() {
            desc.default_settlement_account.to_string()
        } else {
            s
        }
    };
    Ok(PublicProviderSummary {
        provider: desc.id.to_string(),
        name: desc.name.to_string(),
        short_name: desc.short_name.to_string(),
        tagline: desc.tagline.to_string(),
        region: desc.region.to_string(),
        enabled: integ.enabled,
        configured,
        ready: integ.enabled && configured,
        environment: integ.environment.clone(),
        simulate_locally: integ.simulate_locally,
        flows: desc.flows.iter().map(|s| s.to_string()).collect(),
        supports_stk_push: desc.flows.contains(&"stk_push"),
        supports_checkout_link: desc.flows.contains(&"checkout_link"),
        settlement_account: settlement,
    })
}

fn to_admin_view(integ: &StoredIntegration) -> AppResult<IntegrationAdminView> {
    let desc = provider_descriptor(&integ.provider)?;
    let configured = is_provider_configured(integ);
    let mut masked = Map::new();
    let mut flags = Map::new();
    for &key in desc.secret_keys {
        let raw = secret_str(&integ.secrets, key);
        let present = !raw.is_empty();
        flags.insert(key.to_string(), Value::Bool(present));
        masked.insert(key.to_string(), Value::String(mask_secret(&raw)));
    }
    Ok(IntegrationAdminView {
        provider: desc.id.to_string(),
        name: desc.name.to_string(),
        short_name: desc.short_name.to_string(),
        tagline: desc.tagline.to_string(),
        region: desc.region.to_string(),
        enabled: integ.enabled,
        configured,
        ready: integ.enabled && configured,
        environment: integ.environment.clone(),
        simulate_locally: integ.simulate_locally,
        flows: desc.flows.iter().map(|s| s.to_string()).collect(),
        webhook_path: desc.webhook_path.to_string(),
        public_config: Value::Object(integ.public_config.clone()),
        masked_secrets: Value::Object(masked),
        secret_flags: Value::Object(flags),
        last_tested_at: integ.last_tested_at.clone(),
        last_test_status: integ.last_test_status.clone(),
        last_test_message: integ.last_test_message.clone(),
        updated_at: integ.updated_at.clone(),
    })
}

fn pub_str(map: &Map<String, Value>, key: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn secret_str(map: &Map<String, Value>, key: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn mask_secret(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 6 {
        return "••••••".to_string();
    }
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("••••••••{tail}")
}

pub fn normalize_kenyan_phone(raw: &str) -> AppResult<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    let normalized = if digits.len() == 10 && (digits.starts_with("07") || digits.starts_with("01"))
    {
        format!("254{}", &digits[1..])
    } else if digits.len() == 9 && (digits.starts_with('7') || digits.starts_with('1')) {
        format!("254{digits}")
    } else if digits.len() == 12 && digits.starts_with("254") {
        digits
    } else {
        return Err(AppError::bad_request(
            "Enter a valid M-Pesa phone number (e.g. 0712345678, 0112345678, or 254712345678).",
        ));
    };
    Ok(normalized)
}

fn generate_simulated_receipt(provider: &str) -> String {
    let code = Uuid::new_v4().simple().to_string()[..8].to_uppercase();
    match provider {
        "mpesa" => format!("UB{code}"),
        "paystack" => format!("PSK-{code}"),
        "flutterwave" => format!("FLW-{code}"),
        "stripe" => format!("pi_sim_{}", code.to_lowercase()),
        "pesapal" => format!("PSP-{code}"),
        _ => format!("SIM-{code}"),
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn verify_stripe_signature(header: &str, raw_body: &[u8], secret: &str) -> AppResult<()> {
    let mut timestamp = "";
    let mut signatures: Vec<&str> = Vec::new();
    for part in header.split(',') {
        let part = part.trim();
        if let Some(t) = part.strip_prefix("t=") {
            timestamp = t.trim();
        } else if let Some(v1) = part.strip_prefix("v1=") {
            signatures.push(v1.trim());
        }
    }
    if timestamp.is_empty() || signatures.is_empty() {
        return Err(AppError::unauthorized(
            "Missing or malformed Stripe-Signature header.",
        ));
    }

    let mut signed_payload = Vec::with_capacity(timestamp.len() + 1 + raw_body.len());
    signed_payload.extend_from_slice(timestamp.as_bytes());
    signed_payload.push(b'.');
    signed_payload.extend_from_slice(raw_body);

    for sig_hex in signatures {
        if let Ok(sig_bytes) = hex::decode(sig_hex) {
            let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
                .map_err(|_| AppError::internal("HMAC init failed"))?;
            mac.update(&signed_payload);
            if mac.verify_slice(&sig_bytes).is_ok() {
                return Ok(());
            }
        }
    }
    Err(AppError::unauthorized(
        "Stripe webhook signature verification failed.",
    ))
}

async fn find_request_id_by_ref_or_provider(
    state: &AppState,
    provider: &str,
    lookup: &str,
) -> AppResult<Option<String>> {
    let p = provider.to_string();
    let key = lookup.to_string();
    state
        .db
        .with_conn(move |conn| {
            conn.query_row(
                "SELECT id FROM payment_requests
                 WHERE provider = ?1 AND (reference = ?2 OR provider_request_id = ?2)
                 LIMIT 1",
                params![p, key],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .map_err(AppError::from)
        })
        .await
}

fn fetch_payment_request_by_id(
    conn: &Connection,
    id: &str,
) -> AppResult<Option<PaymentRequestRecord>> {
    conn.query_row(
        "SELECT id, reference, provider, flow, environment, simulated, status,
                amount_cents, currency_code, customer_name, customer_phone, customer_email,
                description, source_type, source_id, contact_id,
                provider_request_id, provider_merchant_id, provider_receipt, checkout_url,
                target_account, ledger_transaction_id, auto_reconcile, failure_reason,
                created_at, updated_at, completed_at
         FROM payment_requests
         WHERE id = ?1",
        params![id],
        map_payment_request,
    )
    .optional()
    .map_err(AppError::from)
}

fn map_payment_request(r: &rusqlite::Row<'_>) -> rusqlite::Result<PaymentRequestRecord> {
    Ok(PaymentRequestRecord {
        id: r.get(0)?,
        reference: r.get(1)?,
        provider: r.get(2)?,
        flow: r.get(3)?,
        environment: r.get(4)?,
        simulated: r.get::<_, i64>(5)? != 0,
        status: r.get(6)?,
        amount_cents: r.get(7)?,
        currency_code: r.get(8)?,
        customer_name: r.get(9)?,
        customer_phone: r.get(10)?,
        customer_email: r.get(11)?,
        description: r.get(12)?,
        source_type: r.get(13)?,
        source_id: r.get(14)?,
        contact_id: r.get(15)?,
        provider_request_id: r.get(16)?,
        provider_merchant_id: r.get(17)?,
        provider_receipt: r.get(18)?,
        checkout_url: r.get(19)?,
        target_account: r.get(20)?,
        ledger_transaction_id: r.get(21)?,
        auto_reconcile: r.get::<_, i64>(22)? != 0,
        failure_reason: r.get(23)?,
        created_at: r.get(24)?,
        updated_at: r.get(25)?,
        completed_at: r.get(26)?,
    })
}
