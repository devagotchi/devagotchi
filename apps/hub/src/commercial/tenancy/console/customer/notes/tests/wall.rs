//! The database's own wall around the staff's notes (migration 0080): acting as the customer the
//! notes are about, in their own space's scope, or as nobody, the hub's role sees none of them and
//! writes none; acting as staff who may read customers, it sees them. Whatever a handler forgets,
//! the notes never reach the customer.

use crate::commercial::tenancy::console::customer::tests::{customer, hub};
use crate::commercial::tenancy::web::tests::operator::operator_cookie;
use crate::identity::accounts::identities::Proven;
use crate::identity::authz::store::act_as;

/// How many notes the hub's role sees about `tenant`, acting as `who` (empty: as nobody), scoped
/// to `scope`.
async fn seen(
    hub: &crate::commercial::tenancy::tests::tenants::Hosted,
    who: &str,
    scope: &str,
    tenant: &str,
) -> i64 {
    let mut connection = hub.accounts.store().pool().begin().await.unwrap();
    hub.accounts
        .store()
        .scope(&mut connection, scope)
        .await
        .unwrap();
    if !who.is_empty() {
        act_as(&mut connection, who).await.unwrap();
    }
    sqlx::query_scalar("SELECT COUNT(*) FROM tenancy_notes WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&mut *connection)
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_database_shows_the_notes_to_staff_alone_and_takes_none_from_the_customer() {
    let Some(hub) = hub().await else {
        return;
    };
    let owner = operator_cookie(&hub).await;
    let (account, tenant, _) = customer(&hub, "lin@example.com").await;
    let note = serde_json::json!({ "tenant": tenant, "text": "Pays on Friday." });
    let (status, _) = crate::commercial::tenancy::console::customer::tests::call(
        &hub,
        "/api/v1/tenancy/notes",
        Some(note),
        &owner,
    )
    .await;
    assert_eq!(status, 200);
    // The hub's role, as the queries run: no superuser, no way past row-level security.
    let mut connection = hub.accounts.store().pool().begin().await.unwrap();
    let role: (String, bool, bool) = sqlx::query_as(
        "SELECT current_user::text, rolsuper, rolbypassrls FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&mut *connection)
    .await
    .unwrap();
    assert_eq!(role, ("devagotchi_hub".to_string(), false, false));
    drop(connection);

    assert_eq!(
        seen(&hub, &account, &tenant, &tenant).await,
        0,
        "the customer, in their own space"
    );
    assert_eq!(seen(&hub, "", &tenant, &tenant).await, 0, "nobody");
    let home = hub.accounts.home_tenant().await.unwrap();
    let operator = hub
        .accounts
        .sign_in_identity(&Proven {
            provider: "github".into(),
            subject: "42".into(),
            verified_email: None,
            name: None,
        })
        .await
        .unwrap()
        .id;
    assert_eq!(seen(&hub, &operator, &home, &tenant).await, 1, "the owner");

    // Written as the customer, about themselves, the database refuses it.
    let mut connection = hub.accounts.store().pool().begin().await.unwrap();
    hub.accounts
        .store()
        .scope(&mut connection, &tenant)
        .await
        .unwrap();
    act_as(&mut connection, &account).await.unwrap();
    let written = sqlx::query(
        "INSERT INTO tenancy_notes (id, tenant_id, author, body, created_at)
         VALUES ('note_aaaaaaaaaaaaaaaa', $1, $2, 'mine', 1)",
    )
    .bind(&tenant)
    .bind(&account)
    .execute(&mut *connection)
    .await;
    assert!(
        written.is_err(),
        "row-level security refuses the customer's note"
    );
}
