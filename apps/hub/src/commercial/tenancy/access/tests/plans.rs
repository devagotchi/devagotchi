//! A plan holds a tenant to what it gives; each tenant's access is its own, in Postgres too.

use super::*;

#[tokio::test]
async fn a_plan_holds_a_tenant_to_its_ai_apps_and_a_lost_plan_reads_as_the_default() {
    let cell = Arc::new(SiteCell::new(site()));
    for (_test, accounts) in stores(&cell, &[]).await {
        let (made, _) = first_connect(&accounts, 1).await;
        let client = accounts
            .register_client("An AI", &["https://ai.example.net/cb".to_string()])
            .await
            .unwrap();
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = crate::identity::accounts::oauth::s256(verifier);
        let connect = || async {
            let code = accounts
                .issue_code(
                    &client.id,
                    &made.id,
                    "https://ai.example.net/cb",
                    &challenge,
                    "https://hub.example.org/mcp",
                    "mcp",
                    crate::engine::config::AiSession::default(),
                )
                .await?;
            accounts
                .exchange_code(
                    &code,
                    &client.id,
                    "https://ai.example.net/cb",
                    verifier,
                    None,
                )
                .await
        };
        // The free plan's one AI app: the second is refused in the site's words.
        connect().await.unwrap();
        let refused = connect().await.unwrap_err();
        assert_eq!(refused.code, "plan_limit");
        assert!(
            refused.message.contains("Starter")
                && refused.message.contains("1 assistant")
                && refused.message.contains("https://hub.example.org/#plans"),
            "{}",
            refused.message
        );
        // The team plan has room for ten.
        accounts
            .set_plan(&made.tenant, "team", "acct_operator")
            .await
            .unwrap();
        connect().await.unwrap();
        // A plan the site no longer lists is the default plan again.
        sqlx::query("UPDATE tenancy_access SET plan = 'retired' WHERE tenant_id = $1")
            .bind(&made.tenant)
            .execute(accounts.store().admin())
            .await
            .unwrap();
        let access = accounts.access_of(&made.tenant).await.unwrap().unwrap();
        assert_eq!(
            accounts.plan_of(&made.tenant, &access).map(|plan| plan.id),
            Some("free".to_string())
        );
        assert_eq!(connect().await.unwrap_err().code, "plan_limit");
    }
}

#[tokio::test]
async fn on_postgres_a_tenants_access_is_its_own_and_the_operators_list_names_tenants_only() {
    let test = or_skip!(testing::postgres());
    let accounts = Accounts::open(test.store.clone())
        .await
        .unwrap()
        .with_tenancy(hosted(), Vec::new())
        .with_site(Arc::new(SiteCell::new(site())), HUB)
        .with_flags(flags(&test.store).await);
    sign_up(&accounts, "waiting_list").await;
    assert!(accounts.store().enforced());
    let (a, _) = first_connect(&accounts, 1).await;
    let (b, _) = first_connect(&accounts, 2).await;
    let mut hub = accounts.store().pool().begin().await.unwrap();
    let count =
        |filter: &str| sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM tenancy_access {filter}"));
    let unscoped: i64 = sqlx::query_scalar(count(""))
        .fetch_one(&mut *hub)
        .await
        .unwrap();
    assert_eq!(unscoped, 0, "unscoped, no tenant's row");
    accounts.store().scope(&mut hub, &a.tenant).await.unwrap();
    let mine: i64 = sqlx::query_scalar(count(""))
        .fetch_one(&mut *hub)
        .await
        .unwrap();
    assert_eq!(mine, 1, "scoped to A: A's row alone");
    let changed = sqlx::query("UPDATE tenancy_access SET state = 'admitted' WHERE tenant_id = $1")
        .bind(&b.tenant)
        .execute(&mut *hub)
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(changed, 0, "B's row, from A's scope");
    // The operator's list answers ids in one state, across tenants, and nothing else.
    let listed = accounts
        .store()
        .tenants_in(&mut hub, WAITING, 10)
        .await
        .unwrap();
    assert_eq!(listed.len(), 2);
    assert!(listed.contains(&a.tenant) && listed.contains(&b.tenant));
    hub.rollback().await.unwrap();
    assert!(
        accounts
            .access_of(&b.tenant)
            .await
            .unwrap()
            .unwrap()
            .waiting
    );
}
