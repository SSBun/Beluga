use beluga::input::{binding_bytes, Binding, InputAction, InputRouter};

#[test]
fn detached_router_flushes_pending_bytes_and_cannot_capture_any_more_keys() {
    let mut router = InputRouter::default();
    let bindings = vec![Binding {
        bytes: b"\x1b[A".to_vec(),
        action: "up".into(),
    }];
    assert!(router.route(b"\x1b[", &bindings).is_empty());
    assert_eq!(router.detach(), b"\x1b[");
    let bytes = b"A\x1b[A\t\r\x1b[I\x1b[200~paste\x1b[201~";
    assert_eq!(
        router.route(bytes, &bindings),
        vec![InputAction::Forward(bytes.to_vec())]
    );
    assert!(router.flush(&bindings).is_empty());
}

#[test]
fn focus_reports_are_consumed_but_pasted_reports_remain_literal() {
    let mut router = InputRouter::default();
    assert!(router.route(b"\x1b[", &[]).is_empty());
    assert_eq!(
        router.route(b"Iabc\x1b[O", &[]),
        vec![
            InputAction::Focus(true),
            InputAction::Forward(b"abc".to_vec()),
            InputAction::Focus(false)
        ]
    );
    assert_eq!(
        router.route(b"\x1b[200~\x1b[I\x1b[O\x1b[201~", &[]),
        vec![InputAction::Forward(
            b"\x1b[200~\x1b[I\x1b[O\x1b[201~".to_vec()
        )]
    );
}

#[test]
fn control_aliases_match_legacy_bindings() {
    assert_eq!(binding_bytes("control+n"), Some(vec![14]));
    assert_eq!(binding_bytes("ctrl+n"), Some(vec![14]));
    assert_eq!(binding_bytes("shift+tab"), Some(b"\x1b[Z".to_vec()));
}

#[test]
fn fragmented_paste_preserves_every_byte() {
    let mut router = InputRouter::default();
    assert!(router.route(b"\x1b[20", &bindings()).is_empty());
    let mut result = router.route(b"0~a\r\x1b[20", &bindings());
    result.extend(router.route(b"1~", &bindings()));
    let mut bytes = Vec::new();
    for action in result {
        match action {
            InputAction::Forward(data) => bytes.extend(data),
            _ => panic!("粘贴触发了菜单动作"),
        }
    }
    assert_eq!(bytes, b"\x1b[200~a\r\x1b[201~");
}

fn bindings() -> Vec<Binding> {
    vec![
        Binding {
            bytes: b"\x1b".to_vec(),
            action: "hide".into(),
        },
        Binding {
            bytes: b"\x1b[B".to_vec(),
            action: "down".into(),
        },
        Binding {
            bytes: b"\r".to_vec(),
            action: "insert".into(),
        },
    ]
}

#[test]
fn unbound_input_remains_byte_exact() {
    let mut router = InputRouter::default();
    let text = "git 中\x1b[1;5C".as_bytes();
    assert_eq!(
        router.route(text, &bindings()),
        vec![InputAction::Forward(text.to_vec())]
    );
}
#[test]
fn fragmented_arrow_is_one_action_not_escape() {
    let mut router = InputRouter::default();
    assert!(router.route(b"\x1b", &bindings()).is_empty());
    assert_eq!(
        router.route(b"[B", &bindings()),
        vec![InputAction::Action("down".into(), b"\x1b[B".to_vec())]
    );
}
#[test]
fn bracketed_paste_does_not_trigger_menu_actions() {
    let mut router = InputRouter::default();
    let data = b"\x1b[200~echo hi\r\x1b[201~";
    assert_eq!(
        router.route(data, &bindings()),
        vec![InputAction::Forward(data.to_vec())]
    );
}
#[test]
fn standalone_escape_waits_then_hides() {
    let mut router = InputRouter::default();
    assert!(router.route(b"\x1b", &bindings()).is_empty());
    assert_eq!(
        router.flush(&bindings()),
        vec![InputAction::Action("hide".into(), vec![27])]
    );
}
