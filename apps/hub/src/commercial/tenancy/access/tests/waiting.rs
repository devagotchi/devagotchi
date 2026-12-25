//! A new tenant waits while sign-ups are on the waiting list and is let in when they open; the
//! home tenant and the tenants from before early access are always in.

use super::*;

#[tokio::test]
async fn a_new_tenant_waits_in_early_access_and_is_let_in_when_sign_up_opens() {
    let cell = Arc::new(SiteCell::new(site()));
    for (_test, accounts) in stores(&cell, &[]).await {
        sign_up(&accounts, "waiting_list").await;
        let home = accounts.home_tenant().await.unwrap();
        let (made, session) = first_connect(&accounts, 1).await;
        let access = made.access.clone().unwrap();
        assert!(
            access.waiting && access.waiting_since.is_some(),
            "{access:?}"
        );
        assert_eq!(access.plan.as_deref(), Some("free"), "the default plan");
        assert_eq!(seen(&accounts, &session).await, access, "kept, unchanged");
        let chain = accounts.events(&made.tenant, 20).await.unwrap();
        assert_eq!(events(&chain, "tenant.waiting").len(), 1);
        assert!(events(&chain, "tenant.admitted").is_empty());
        // The account is secured as ever while it waits.
        let secured = accounts
            .link_identity(&made.id, &proven("github", "7", None))
            .await
            .unwrap();
        assert!(!secured.provisional);
        assert!(seen(&accounts, &session).await.waiting);

        // Sign-up opens: its next request lets it in, as open sign-up, in both chains.
        sign_up(&accounts, "open").await;
        let access = seen(&accounts, &session).await;
        assert!(!access.waiting, "{access:?}");
        assert_eq!(access.admitted_by.as_deref(), Some(OPEN_SIGN_UP));
        assert!(access.admitted_at.is_some());
        let chain = accounts.events(&made.tenant, 20).await.unwrap();
        let admitted = events(&chain, "tenant.admitted");
        assert_eq!(admitted.len(), 1);
        assert_eq!(
            (admitted[0].actor.as_str(), admitted[0].detail.as_str()),
            ("hub", OPEN_SIGN_UP)
        );
        let at_home = events(
            &accounts.events(&home, 50).await.unwrap(),
            "tenant.admitted",
        );
        assert_eq!(at_home.len(), 1);
        assert!(at_home[0].detail.starts_with(&made.tenant), "{at_home:?}");
        // A tenant made now is in at once.
        let (open, _) = first_connect(&accounts, 2).await;
        assert!(!open.access.clone().unwrap().waiting);

        // Early access again: nobody already in is put back; a new tenant waits.
        sign_up(&accounts, "waiting_list").await;
        assert!(!seen(&accounts, &session).await.waiting);
        let (later, _) = first_connect(&accounts, 3).await;
        assert!(later.access.clone().unwrap().waiting);
        for tenant in [&made.tenant, &open.tenant, &later.tenant, &home] {
            assert!(accounts.chain_intact(tenant).await.unwrap(), "{tenant}");
        }
    }
}

#[tokio::test]
async fn the_operators_home_tenant_is_always_in() {
    let cell = Arc::new(SiteCell::new(site()));
    for (_test, accounts) in stores(&cell, &["github:42"]).await {
        sign_up(&accounts, "waiting_list").await;
        let home = accounts.home_tenant().await.unwrap();
        let kept = accounts.access_of(&home).await.unwrap().unwrap();
        assert!(!kept.waiting);
        let owner = accounts
            .sign_in_identity(&proven("github", "42", None))
            .await
            .unwrap();
        assert!(owner.owner && owner.tenant == home);
        // Even marked waiting under the API, its next request lets it in.
        sqlx::query("UPDATE tenancy_access SET state = 'waiting' WHERE tenant_id = $1")
            .bind(&home)
            .execute(accounts.store().admin())
            .await
            .unwrap();
        assert_eq!(
            accounts
                .account_access(&owner.id)
                .await
                .unwrap()
                .map(|a| a.waiting),
            Some(false)
        );
        // A stranger's sign-in makes a tenant of its own, waiting.
        let stranger = accounts
            .sign_in_identity(&proven("google", "g-1", Some("sam@example.org")))
            .await
            .unwrap();
        assert!(
            accounts
                .access_of(&stranger.tenant)
                .await
                .unwrap()
                .unwrap()
                .waiting
        );
    }
}

#[tokio::test]
async fn tenants_from_before_early_access_are_in() {
    let url = or_skip!(testing::empty_postgres());
    // A hosted hub's store as migration 7 left it, with a person's tenant in it.
    testing::migrated_to(&url, 7).await;
    let mut old = <sqlx::AnyConnection as sqlx::Connection>::connect(&url)
        .await
        .unwrap();
    let prefix = "devagotchi.";
    for sql in [
        format!(
            "INSERT INTO {prefix}tenancy_tenants (id, home, created_at) VALUES ('t-old', 0, 5)"
        ),
        format!(
            "INSERT INTO {prefix}auth_accounts (tenant_id, id, name, owner, created_at, provisional)
             VALUES ('t-old', 'acct_old', 'Old', 0, 5, 0)"
        ),
    ] {
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .execute(&mut old)
            .await
            .unwrap();
    }
    <sqlx::AnyConnection as sqlx::Connection>::close(old)
        .await
        .unwrap();
    let store = crate::engine::store::open(&url).await.unwrap();
    let accounts = Accounts::open(store.clone())
        .await
        .unwrap()
        .with_tenancy(hosted(), Vec::new())
        .with_site(Arc::new(SiteCell::new(site())), HUB)
        .with_flags(flags(&store).await);
    sign_up(&accounts, "waiting_list").await;
    let access = accounts.access_of("t-old").await.unwrap().unwrap();
    assert!(!access.waiting, "{access:?}");
    assert_eq!(access.admitted_by.as_deref(), Some("before early access"));
    assert_eq!(access.admitted_at, Some(5));
    assert_eq!(access.plan, None, "the site's default plan");
    let home = accounts.home_tenant().await.unwrap();
    assert!(!accounts.access_of(&home).await.unwrap().unwrap().waiting);
    assert_eq!(
        accounts
            .account_access("acct_old")
            .await
            .unwrap()
            .map(|a| a.waiting),
        Some(false)
    );
}
