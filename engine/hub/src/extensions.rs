//! What a hosted edition adds, and what this core does when nothing is added.
//!
//! The cloud edition ([the plan](../../../.ai/commercial/plans/cloud-edition.md), C2) starts this
//! hub and replaces these pieces. Each default is today's behaviour, so `devagotchi hub
//! serve` changes nothing. Nothing here names a billing provider, a plan catalogue, or a
//! hosted deployment.
//!
//! | Piece | Default here | A hosted edition |
//! |---|---|---|
//! | Plan limits (`projects`, `machines`, `clients`) | the plan the operator set | its own numbers |
//! | Tenant lifecycle | create a tenant on first connect | provisioning, suspend, delete |
//! | In-process events | record nothing | billing usage, chat |
//! | Extra routes | none | its own pages, beside the hub's, asking the hub through [`HubHandle`] |
//! | Payments | none | its billing ([`Extensions::with_billing`]), which Cloud Admin is told of |
//! | An invite's offers | kept on the tenant that took it | applied by its billing ([`HubHandle::offers`]) |
//!
//! Board and account events already leave through signal sinks and, when configured,
//! ClickHouse. Those stay. `EventHook` is an in-process listener for the same process,
//! told about tenant lifecycle. A sink URL is still how events leave the machine.

use std::sync::Arc;

use axum::{
    Router,
    http::{HeaderMap, StatusCode},
    response::Response,
};
use devagotchi_contracts::BridgeResult;

use crate::tenancy::invites::model::TenantOffers;

/// How many of one kind a tenant may hold. `Unset` leaves the hub's own config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    Unset,
    Unlimited,
    AtMost(u32),
}

/// A tenant's plan limits. Return `None` for a key to keep the limit the operator set
/// on the site plan (`/operator`, `site.json`).
pub trait PlanPolicy: Send + Sync {
    fn limit(&self, tenant: &str, key: &str) -> Option<Limit> {
        let _ = (tenant, key);
        None
    }
}

/// What happened to a tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TenantChange {
    /// The hub made the tenant (first connect, or a sign-in that made an account).
    Created,
    /// An edition suspended it. This core has no suspend of its own.
    Suspended,
    /// An edition deleted it. This core has no delete of its own.
    Deleted,
}

/// One tenant lifecycle notice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantEvent {
    pub tenant: String,
    pub change: TenantChange,
    /// Why, in the words the caller has (`first connect`, a plan name). Empty when none.
    pub how: String,
}

/// Told when a tenant is created, and when an edition suspends or deletes one.
/// The default does nothing: creating a tenant on first connect is unchanged.
pub trait TenantHooks: Send + Sync {
    fn on_change(&self, event: &TenantEvent) {
        let _ = event;
    }
}

/// An in-process listener beside signal sinks and ClickHouse. The default records nothing.
pub trait EventHook: Send + Sync {
    fn on_event(&self, source: &str, tenant: Option<&str>, kind: &str) {
        let _ = (source, tenant, kind);
    }
}

/// Routes merged onto the hub's after its own are in place. They do not see the hub's
/// state; an edition keeps its own, and asks the hub what its operator's pages need through
/// the [`HubHandle`] `mount_with` is given. The default adds none.
pub trait RouteMount: Send + Sync {
    fn mount(&self, router: Router) -> Router {
        router
    }

    /// `mount`, with the hub's handle for routes that ask the hub (an operator's page). The
    /// default mounts as `mount` does.
    fn mount_with(&self, router: Router, hub: HubHandle) -> Router {
        let _ = hub;
        self.mount(router)
    }
}

/// What an edition's routes may ask the hub (cloud edition C18, C4): who the signed-in operator
/// or person is, what every tenant used, the hub's own page around the edition's words, its
/// store (for the edition's own tables, under its own migration history), its vault (sealing a
/// secret in Postgres-kept form that never goes back to a browser) and its plans (putting a
/// tenant on one, as a payment does). Cloned into each handler. It answers only these; the hub's
/// state stays the hub's.
#[derive(Clone)]
pub struct HubHandle {
    state: crate::AppState,
}

impl HubHandle {
    pub(crate) fn new(state: crate::AppState) -> Self {
        Self { state }
    }

    /// The signed-in operator's account id behind `headers`, on a hosted hub: staff holding every
    /// permission a role can hold (the owner, an Admin); `None` for anyone else
    /// (`tenancy/web/operator.rs`). An edition's endpoint asks its own permission with
    /// [`Self::permitted`] instead.
    pub async fn operator(&self, headers: &HeaderMap) -> Option<String> {
        crate::tenancy::web::operator::operator(&self.state, headers)
            .await
            .map(|subject| subject.id)
    }

    /// The account id behind `headers` when they are on a hosted hub's staff and their roles
    /// include `permission` (`domain:action`, as `crate::authz` names it: `billing:manage`); `None`
    /// for anyone else, and for a name no permission has. An edition's endpoint checks its own
    /// permission with it, as the hub's own Cloud Admin endpoints do
    /// (`authz::http::allowed`).
    pub async fn permitted(&self, headers: &HeaderMap, permission: &str) -> Option<String> {
        let permission = crate::authz::model::Permission::parse(permission)?;
        let subject = crate::tenancy::web::roles::staff(&self.state, headers).await?;
        crate::authz::http::can(&self.state, &subject.id, permission).then_some(subject.id)
    }

    /// What every tenant used in the `days` that end today: `tenancy_usage_get`'s answer
    /// (`tenancy/operator/http.rs`). `days` is one of
    /// [`crate::api::models::tenancy::USAGE_DAYS`].
    pub async fn usage(&self, days: u32) -> BridgeResult<crate::api::models::tenancy::UsageAnswer> {
        crate::tenancy::operator::http::usage_of(&self.state, days).await
    }

    /// The hub's page, in its site's frame, around `body`: HTML the edition escaped itself.
    pub fn page(status: StatusCode, title: &str, body: &str) -> Response {
        crate::web::pages::html(status, title, body)
    }

    /// `text` with HTML's special characters escaped, as the hub's pages escape theirs.
    pub fn escape(text: &str) -> String {
        crate::web::pages::escape(text)
    }

    /// What anyone but the operator gets: the empty 404 an unknown path gets.
    pub fn hidden() -> Response {
        crate::tenancy::web::operator::hidden()
    }

    /// The person signed in behind `headers`: their account, its tenant, and their name.
    pub async fn person(&self, headers: &HeaderMap) -> Option<Person> {
        let hub = self.state.passkeys.as_ref()?;
        let subject = hub.who(headers).await.ok().flatten()?;
        Some(Person {
            account: subject.id,
            tenant: subject.tenant,
            name: subject.name,
        })
    }

    /// The hub's store, for an edition's own tables: it migrates them itself, with its own
    /// history table (`devagotchi_store::Migrator`), inside the hub's database.
    pub fn store(&self) -> Option<crate::store::Store> {
        let hub = self.state.passkeys.as_ref()?;
        Some(hub.accounts().store.clone())
    }

    /// `secret`, sealed with the hub's own key and bound to `name`: what an edition keeps in
    /// its tables in place of a key, which only [`Self::open`] with the same name reads back.
    pub fn seal(&self, name: &str, secret: &str) -> Option<String> {
        Some(self.state.passkeys.as_ref()?.sealer().seal(name, secret))
    }

    /// A value [`Self::seal`] sealed for `name`, opened; `None` when it is not one.
    pub fn open(&self, name: &str, sealed: &str) -> Option<String> {
        self.state
            .passkeys
            .as_ref()?
            .sealer()
            .open_value(name, sealed)
    }

    /// The site's plans, as the hub offers them: id and name, the default first among equals.
    /// The hub's own site as it is now (`HubConfig::site`): an edition's routes are mounted
    /// outside the page middleware, so the page's site would be the built-in one.
    pub fn plans(&self) -> Vec<PlanOffer> {
        let site = self.state.hub.config.site();
        site.info
            .plans
            .iter()
            .map(|plan| PlanOffer {
                id: plan.id.clone(),
                name: crate::site::Ctx::new(&site).plain(&plan.name),
                default: plan.default,
            })
            .collect()
    }

    /// Put `tenant` on `plan`, held as `basis` (`standard`, `comped` or `paid`), as `by` (for a
    /// payment, `billing:<provider>`) did it: what a subscription that starts or ends does.
    pub async fn set_plan(
        &self,
        tenant: &str,
        plan: &str,
        basis: &str,
        by: &str,
    ) -> BridgeResult<()> {
        let hub = self.state.passkeys.as_ref().ok_or_else(|| {
            devagotchi_contracts::BridgeError::new("unavailable", "this hub has no accounts")
        })?;
        let basis = crate::tenancy::access::model::Basis::parse(basis).ok_or_else(|| {
            devagotchi_contracts::BridgeError::new(
                "invalid_grant",
                format!("{basis:?} is not standard, comped or paid"),
            )
        })?;
        let grant = crate::tenancy::access::model::Grant {
            plan: plan.to_string(),
            basis,
            cohort: String::new(),
            note: String::new(),
            ends_at: None,
        };
        hub.accounts().set_grant(tenant, &grant, by).await
    }

    /// The offers `tenant` took with an invite, and that invite (POA&M 316): coupon terms for the
    /// edition's billing to apply; this core keeps them and never applies them.
    pub async fn offers(&self, tenant: &str) -> BridgeResult<Option<TenantOffers>> {
        match &self.state.passkeys {
            Some(hub) => hub.accounts().offers_of(tenant).await,
            None => Ok(None),
        }
    }
}

/// The person signed in, as an edition sees them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub account: String,
    /// Their tenant on a hub that hosts others.
    pub tenant: Option<String>,
    pub name: Option<String>,
}

/// One of the site's plans, as an edition offers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanOffer {
    pub id: String,
    pub name: String,
    pub default: bool,
}

struct CorePlan;
impl PlanPolicy for CorePlan {}
struct CoreTenants;
impl TenantHooks for CoreTenants {}
struct CoreEvents;
impl EventHook for CoreEvents {}
struct CoreRoutes;
impl RouteMount for CoreRoutes {}

/// The pieces a hosted edition replaces. `Extensions::core` is what `devagotchi hub serve` uses.
#[derive(Clone)]
pub struct Extensions {
    pub plan: Arc<dyn PlanPolicy>,
    pub tenants: Arc<dyn TenantHooks>,
    pub events: Arc<dyn EventHook>,
    pub routes: Arc<dyn RouteMount>,
    /// The edition's own tables (billing's, `billing_*`), made at start after the hub's, each
    /// migrator with its own history table.
    pub migrations: Vec<&'static crate::store::Migrator>,
    /// Whether the edition takes payments (its billing): what the engine tells Cloud Admin
    /// (`tenancy_service_get`'s `billing`), so no page guesses it from the build.
    pub billing: bool,
}

impl std::fmt::Debug for Extensions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Extensions")
    }
}

impl Default for Extensions {
    fn default() -> Self {
        Self::core()
    }
}

impl Extensions {
    /// Today's behaviour: the operator's plan limits, a tenant on first connect, no extra routes.
    pub fn core() -> Self {
        Self {
            plan: Arc::new(CorePlan),
            tenants: Arc::new(CoreTenants),
            events: Arc::new(CoreEvents),
            routes: Arc::new(CoreRoutes),
            migrations: Vec::new(),
            billing: false,
        }
    }

    /// The edition takes payments: Cloud Admin shows its payments page and the setup's step.
    pub fn with_billing(mut self) -> Self {
        self.billing = true;
        self
    }

    /// The edition's own tables: `migrations` runs at start, after the hub's and AgenticFF's.
    pub fn with_migrations(mut self, migrations: &'static crate::store::Migrator) -> Self {
        self.migrations.push(migrations);
        self
    }

    pub fn with_plan(mut self, plan: Arc<dyn PlanPolicy>) -> Self {
        self.plan = plan;
        self
    }

    pub fn with_tenants(mut self, tenants: Arc<dyn TenantHooks>) -> Self {
        self.tenants = tenants;
        self
    }

    pub fn with_events(mut self, events: Arc<dyn EventHook>) -> Self {
        self.events = events;
        self
    }

    pub fn with_routes(mut self, routes: Arc<dyn RouteMount>) -> Self {
        self.routes = routes;
        self
    }

    /// A tenant was created. First connect and a sign-in that makes an account call this.
    pub fn tenant_created(&self, tenant: &str, how: &str) {
        self.notify(tenant, TenantChange::Created, how);
    }

    /// An edition suspended a tenant. Staff suspending a space in core's Cloud Admin
    /// (`tenancy::console::customer`) do not call this: there is no change for its resuming yet.
    pub fn tenant_suspended(&self, tenant: &str, how: &str) {
        self.notify(tenant, TenantChange::Suspended, how);
    }

    /// An edition deleted a tenant. This core never deletes one itself.
    pub fn tenant_deleted(&self, tenant: &str) {
        self.notify(tenant, TenantChange::Deleted, "");
    }

    fn notify(&self, tenant: &str, change: TenantChange, how: &str) {
        let kind = match change {
            TenantChange::Created => "tenant.created",
            TenantChange::Suspended => "tenant.suspended",
            TenantChange::Deleted => "tenant.deleted",
        };
        self.tenants.on_change(&TenantEvent {
            tenant: tenant.to_string(),
            change,
            how: how.to_string(),
        });
        self.events.on_event("tenancy", Some(tenant), kind);
    }

    /// The hub's router plus any routes this edition added.
    pub fn mount(&self, router: Router) -> Router {
        self.routes.mount(router)
    }

    /// The hub's router plus any routes this edition added, given the hub's handle.
    pub fn mount_with(&self, router: Router, hub: HubHandle) -> Router {
        self.routes.mount_with(router, hub)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    use axum::{Router, routing::get};

    use super::*;

    struct CapMachines;
    impl PlanPolicy for CapMachines {
        fn limit(&self, tenant: &str, key: &str) -> Option<Limit> {
            assert_eq!(tenant, "t-1");
            (key == "machines").then_some(Limit::AtMost(1))
        }
    }

    #[test]
    fn the_core_plan_leaves_the_operators_limit() {
        assert_eq!(CorePlan.limit("t-1", "machines"), None);
        assert_eq!(CorePlan.limit("t-1", "projects"), None);
        assert_eq!(CorePlan.limit("t-1", "clients"), None);
    }

    #[test]
    fn a_plan_policy_replaces_only_the_limit_it_names() {
        let policy = CapMachines;
        assert_eq!(policy.limit("t-1", "machines"), Some(Limit::AtMost(1)));
        assert_eq!(policy.limit("t-1", "projects"), None);
    }

    #[derive(Default)]
    struct Seen(Mutex<Vec<TenantEvent>>);
    impl TenantHooks for Seen {
        fn on_change(&self, event: &TenantEvent) {
            self.0.lock().expect("seen").push(event.clone());
        }
    }

    struct Counted(AtomicUsize);
    impl EventHook for Counted {
        fn on_event(&self, source: &str, tenant: Option<&str>, kind: &str) {
            assert_eq!(source, "tenancy");
            assert_eq!(tenant, Some("t-1"));
            assert!(kind.starts_with("tenant."));
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[test]
    fn tenant_hooks_hear_create_suspend_and_delete_and_the_core_hooks_do_not() {
        let seen = Arc::new(Seen::default());
        let events = Arc::new(Counted(AtomicUsize::new(0)));
        let ext = Extensions::core()
            .with_tenants(seen.clone())
            .with_events(events.clone());
        ext.tenant_created("t-1", "first connect");
        ext.tenant_suspended("t-1", "unpaid");
        ext.tenant_deleted("t-1");
        let got = seen.0.lock().expect("seen").clone();
        assert_eq!(
            got.iter().map(|event| event.change).collect::<Vec<_>>(),
            vec![
                TenantChange::Created,
                TenantChange::Suspended,
                TenantChange::Deleted
            ]
        );
        assert_eq!(got[0].how, "first connect");
        assert_eq!(got[2].how, "");
        assert_eq!(events.0.load(Ordering::SeqCst), 3);
        // The core hooks accept the same calls and record nothing of their own.
        Extensions::core().tenant_created("t-1", "first connect");
    }

    struct Billing;
    impl RouteMount for Billing {
        fn mount(&self, router: Router) -> Router {
            router.route("/billing/health", get(|| async { "ok" }))
        }
    }

    #[tokio::test]
    async fn extra_routes_are_served_beside_the_hubs() {
        let app = Extensions::core()
            .with_routes(Arc::new(Billing))
            .mount(Router::new().route("/healthz", get(|| async { "hub" })));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let http = reqwest::Client::new();
        let text = |path: &str| {
            let request = http.get(format!("http://{addr}{path}"));
            async move { request.send().await.unwrap().text().await.unwrap() }
        };
        let (health, billing) = (text("/healthz").await, text("/billing/health").await);
        assert_eq!((health.as_str(), billing.as_str()), ("hub", "ok"));
    }

    #[tokio::test]
    async fn the_core_adds_no_route() {
        let app = Extensions::core().mount(Router::new());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let status = reqwest::get(format!("http://{addr}/billing/health"))
            .await
            .unwrap()
            .status();
        assert_eq!(status, reqwest::StatusCode::NOT_FOUND);
    }
}
