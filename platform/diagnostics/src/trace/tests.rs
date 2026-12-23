use super::*;

/// The process-wide window and the level-2 list are one per process: the tests of them take turns.
static GLOBAL: Mutex<()> = Mutex::new(());

pub(crate) fn alone() -> std::sync::MutexGuard<'static, ()> {
    GLOBAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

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
async fn a_debug_call_logs_at_debug_in_its_own_task_alone() {
    let _alone = alone();
    debug_off();
    assert!(!debugging());
    let inside = scope(Call::new(true), async { debugging() }).await;
    assert!(inside, "a call made with debug logs at debug");
    assert!(!debug_active(), "and opens no window for the whole process");
    assert!(!debugging(), "nor for anything outside it");
    let plain = scope(Call::new(false), async { debugging() }).await;
    assert!(!plain);
}

#[tokio::test]
async fn an_account_at_level_2_turns_its_call_to_debug_and_is_carried_on() {
    let _alone = alone();
    let account = "acct_trace_test_level2";
    let until = now_ms() + 60_000;
    set_advanced(BTreeMap::from([(account.to_string(), until)]));
    let call = Call::new(false);
    let carried = scope(call.clone(), async {
        assert!(!debugging());
        assert!(!note_account("acct_someone_else"));
        assert!(!debugging());
        assert!(note_account(account));
        (debugging(), context())
    })
    .await;
    assert!(carried.0);
    assert_eq!(carried.1.map(|context| context.debug), Some(true));
    assert!(call.debugging());
    set_advanced(BTreeMap::from([(account.to_string(), now_ms() - 1)]));
    assert!(!advanced(account), "a window that ended is no window");
    set_advanced(BTreeMap::new());
}

#[tokio::test]
async fn the_whole_process_logs_at_debug_until_its_time() {
    let _alone = alone();
    set_debug_until(now_ms() + 60_000);
    assert!(debugging());
    assert!(scope(Call::new(false), async { debugging() }).await);
    set_debug_until(now_ms().saturating_sub(1));
    assert!(!debug_active());
    debug_for(Duration::from_secs(60));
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
