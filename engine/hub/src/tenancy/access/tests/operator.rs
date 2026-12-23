//! An operator lets tenants in on a plan and changes plans, each on the record.

use super::*;

#[tokio::test]
async fn an_operator_lets_tenants_in_on_a_plan_and_changes_plans_on_the_record() {
    let cell = Arc::new(SiteCell::new(site()));
    for (_test, accounts) in stores(&cell, &["github:42"]).await {
        sign_up(&accounts, "waiting_list").await;
        let heard = Arc::new(Mutex::new(Vec::new()));
        let into = heard.clone();
        accounts.on_admitted(Arc::new(move |admitted| {
            into.lock().unwrap().push(admitted)
        }));
        let operator = accounts
            .sign_in_identity(&proven("github", "42", None))
            .await
            .unwrap();
        let home = operator.tenant.clone();
        // Three waiting, oldest first; one with a verified address.
        let mut waiting = Vec::new();
        for n in 1..=3u8 {
            let (made, _) = first_connect(&accounts, n).await;
            if n == 2 {
                accounts
                    .link_identity(&made.id, &proven("google", "g-2", Some("Two@Example.org")))
                    .await
                    .unwrap();
            }
            sqlx::query("UPDATE tenancy_access SET waiting_since = $2 WHERE tenant_id = $1")
                .bind(&made.tenant)
                .bind(i64::from(n) * 100)
                .execute(accounts.store().admin())
                .await
                .unwrap();
            waiting.push(made.tenant);
        }
        assert_eq!(accounts.tenants_in(WAITING, 10).await.unwrap(), waiting);
        assert_eq!(accounts.tenants_in(WAITING, 2).await.unwrap(), waiting[..2]);
        assert_eq!(
            accounts.tenants_in(ADMITTED, 10).await.unwrap(),
            [home.clone()]
        );

        // Unknown plans and tenants are refused, and nothing changes.
        let unknown = accounts
            .admit(&waiting[..1], Some("gold"), &operator.id)
            .await
            .unwrap_err();
        assert_eq!(unknown.code, "unknown_plan");
        let nobody = accounts
            .admit(&[waiting[0].clone(), "t-nobody".into()], None, &operator.id)
            .await
            .unwrap_err();
        assert_eq!(nobody.code, "unknown_tenant");
        assert_eq!(accounts.tenants_in(WAITING, 10).await.unwrap(), waiting);

        // Two let in at once on the team plan; the third still waits.
        let admitted = accounts
            .admit(&waiting[..2], Some("team"), &operator.id)
            .await
            .unwrap();
        assert_eq!(admitted.len(), 2);
        assert_eq!(admitted[1].email.as_deref(), Some("two@example.org"));
        assert_eq!(admitted[0].email, None);
        assert_eq!(
            *heard.lock().unwrap(),
            admitted,
            "each one let in is heard of"
        );
        for tenant in &waiting[..2] {
            let access = accounts.access_of(tenant).await.unwrap().unwrap();
            assert!(!access.waiting);
            assert_eq!(access.admitted_by.as_deref(), Some(operator.id.as_str()));
            assert_eq!(access.plan.as_deref(), Some("team"));
            let chain = events(
                &accounts.events(tenant, 20).await.unwrap(),
                "tenant.admitted",
            );
            assert_eq!(chain.len(), 1);
            assert_eq!(chain[0].actor, operator.id, "the operator is the actor");
        }
        assert_eq!(
            accounts.tenants_in(WAITING, 10).await.unwrap(),
            waiting[2..]
        );
        // Letting in one already in changes nothing and is heard of no more.
        assert!(
            accounts
                .admit(&waiting[..1], Some("free"), &operator.id)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(heard.lock().unwrap().len(), 2);

        // A plan change, on the record in the tenant's chain and the home tenant's.
        accounts
            .set_plan(&waiting[0], "free", &operator.id)
            .await
            .unwrap();
        assert_eq!(
            accounts
                .access_of(&waiting[0])
                .await
                .unwrap()
                .unwrap()
                .plan
                .as_deref(),
            Some("free")
        );
        assert_eq!(
            accounts
                .set_plan(&waiting[0], "gold", &operator.id)
                .await
                .unwrap_err()
                .code,
            "unknown_plan"
        );
        assert_eq!(
            accounts
                .set_plan("t-nobody", "free", &operator.id)
                .await
                .unwrap_err()
                .code,
            "unknown_tenant"
        );
        let at_home = accounts.events(&home, 50).await.unwrap();
        assert_eq!(events(&at_home, "tenant.admitted").len(), 2);
        let plans = events(&at_home, "tenant.plan");
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].detail, format!("{}: free", waiting[0]));
        assert_eq!(plans[0].actor, operator.id);
        assert_eq!(
            events(
                &accounts.events(&waiting[0], 20).await.unwrap(),
                "tenant.plan"
            )
            .len(),
            1
        );
        for tenant in waiting.iter().chain([&home]) {
            assert!(accounts.chain_intact(tenant).await.unwrap(), "{tenant}");
        }
    }
}
