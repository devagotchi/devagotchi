use super::*;

#[tokio::test]
async fn a_call_carries_its_id_and_gathers_the_hops_of_its_task() {
    assert!(current().is_none());
    record(Hop {
        name: "lost".into(),
        micros: 1,
    });
    let call = Call::new(false);
    let id = call.request_id().to_string();
    assert!(devagotchi_contracts::valid_request_id(&id), "{id}");
    let inner = scope(call.clone(), async {
        record(Hop {
            name: "broker".into(),
            micros: 400,
        });
        extend(vec![Hop {
            name: "render".into(),
            micros: 300,
        }]);
        request_id()
    })
    .await;
    assert_eq!(inner.as_deref(), Some(id.as_str()));
    let names: Vec<String> = call.hops().into_iter().map(|hop| hop.name).collect();
    assert_eq!(names, ["broker", "render"]);
}

#[tokio::test]
async fn a_debug_call_opens_the_window_and_it_closes() {
    debug_off();
    assert!(!debug_active());
    scope(Call::new(true), async {}).await;
    assert!(debug_active());
    debug_off();
    assert!(!debug_active());
}

#[test]
fn a_request_id_from_elsewhere_is_taken_only_when_plain() {
    let plain = TraceContext {
        request_id: "r-abc".into(),
        debug: false,
    };
    assert_eq!(accepted(Some(plain.clone())), Some(plain));
    let odd = TraceContext {
        request_id: "r abc\n".into(),
        debug: true,
    };
    assert_eq!(accepted(Some(odd)), None);
}
