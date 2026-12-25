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
