//! Tests of the scene rules.

use std::collections::BTreeMap;

use crate::{
    Command, Easing, Effect, Event, FontStyle, INJECTION, MAX_CAMERAS, MAX_DEPTH, MAX_DURATION,
    MAX_NODES, NodeKind, PropsUpdate, ROOT, Scene, SceneError, Selector, SurfaceInfo,
    SurfaceRequest, Transform, overlay_id,
};

fn group(id: &str, parent: &str) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: parent.into(),
        props: PropsUpdate::default(),
    }
}

fn attach(surface: &str, parent: &str) -> Command {
    Command::Attach {
        surface: surface.into(),
        parent: parent.into(),
    }
}

fn scene_with_surface() -> Scene {
    let mut scene = Scene::default();
    scene.add_surface("s1", SurfaceInfo::default());
    scene
}

#[test]
fn a_failed_command_rolls_back_the_whole_transaction() {
    let mut scene = Scene::default();
    let before = scene.clone();
    let err = scene
        .apply("wm", &[group("work", ROOT), group("x", "missing")])
        .unwrap_err();
    assert_eq!(err.index, 1);
    assert_eq!(err.error, SceneError::Missing("missing".into()));
    assert_eq!(scene, before);
}

/// Queries copy the ids of all nodes, so none is a text of its own.
#[test]
fn an_id_has_a_limit() {
    let mut scene = Scene::default();
    scene
        .apply("wm", &[group(&"i".repeat(1024), ROOT)])
        .unwrap();
    assert!(
        scene
            .apply("wm", &[group(&"i".repeat(1025), ROOT)])
            .is_err()
    );
}

/// An empty update is no request of the look (D58).
#[test]
fn only_the_owner_changes_a_node() {
    let mut scene = Scene::default();
    scene.apply("view", &[group("work", ROOT)]).unwrap();
    let update = Command::Update {
        id: "work".into(),
        props: PropsUpdate {
            visible: Some(false),
            ..PropsUpdate::default()
        },
    };
    let err = scene
        .apply("agent", std::slice::from_ref(&update))
        .unwrap_err();
    assert_eq!(
        err.error,
        SceneError::NotOwner("work".into(), "view".into())
    );
    let empty = Command::Update {
        id: "work".into(),
        props: PropsUpdate::default(),
    };
    let err = scene.apply("agent", &[empty]).unwrap_err();
    assert_eq!(
        err.error,
        SceneError::NotOwner("work".into(), "view".into())
    );
    scene.apply("view", &[update]).unwrap();
}

#[test]
fn a_child_under_a_foreign_group_keeps_its_own_owner() {
    let mut scene = scene_with_surface();
    scene.apply("view", &[group("work", ROOT)]).unwrap();
    scene.apply("wm", &[attach("s1", "work")]).unwrap();
    assert_eq!(scene.node("s1").unwrap().owner.as_deref(), Some("wm"));
    assert_eq!(scene.node("work").unwrap().owner.as_deref(), Some("view"));
}

#[test]
fn an_owned_surface_cannot_be_taken() {
    let mut scene = scene_with_surface();
    scene.apply("wm", &[attach("s1", ROOT)]).unwrap();
    let err = scene.apply("agent", &[attach("s1", ROOT)]).unwrap_err();
    assert_eq!(err.error, SceneError::NotOwner("s1".into(), "wm".into()));
}

#[test]
fn disconnect_removes_nodes_and_detaches_surfaces() {
    let mut scene = scene_with_surface();
    scene
        .apply("wm", &[group("tiles", ROOT), attach("s1", "tiles")])
        .unwrap();
    assert_eq!(scene.disconnect("wm"), vec![Effect::Detached("s1".into())]);
    assert!(scene.node("tiles").is_none());
    let s1 = scene.node("s1").unwrap();
    assert_eq!((s1.parent.as_deref(), s1.owner.as_deref()), (None, None));
    assert_eq!(scene.node(ROOT).unwrap().children, Vec::<String>::new());
}

#[test]
fn removing_a_group_detaches_foreign_surfaces_inside() {
    let mut scene = scene_with_surface();
    scene.apply("view", &[group("work", ROOT)]).unwrap();
    scene.apply("wm", &[attach("s1", "work")]).unwrap();
    scene
        .apply(
            "view",
            &[Command::Remove {
                id: "work".into(),
                to: None,
            }],
        )
        .unwrap();
    assert_eq!(scene.node("s1").unwrap().parent, None);
}

#[test]
fn move_into_own_subtree_is_rejected() {
    let mut scene = Scene::default();
    scene
        .apply("wm", &[group("a", ROOT), group("b", "a")])
        .unwrap();
    let mv = Command::Move {
        id: "a".into(),
        parent: Some("b".into()),
        index: None,
    };
    let err = scene.apply("wm", &[mv]).unwrap_err();
    assert_eq!(err.error, SceneError::Cycle("a".into()));
}

#[test]
fn configure_and_focus_become_effects_for_owned_surfaces() {
    let mut scene = scene_with_surface();
    let effects = scene
        .apply(
            "wm",
            &[
                attach("s1", ROOT),
                Command::Configure {
                    surface: "s1".into(),
                    size: Some([800, 600]),
                    states: vec![],
                },
                Command::Focus {
                    surface: Some("s1".into()),
                },
            ],
        )
        .unwrap();
    assert_eq!(effects.len(), 2);
    assert_eq!(effects[1], Effect::Focus(Some("s1".into())));
}

#[test]
fn reset_puts_surfaces_in_a_grid_without_owner() {
    let mut scene = scene_with_surface();
    scene.add_surface("s2", SurfaceInfo::default());
    scene
        .apply("wm", &[group("tiles", ROOT), attach("s1", "tiles")])
        .unwrap();
    let effects = scene.reset([100.0, 0.0, 1000.0, 500.0]);
    assert!(scene.node("tiles").is_none());
    assert_eq!(scene.node(ROOT).unwrap().children, vec!["s1", "s2"]);
    assert_eq!(
        scene.node("s2").unwrap().props.transform,
        Transform::translate(600.0, 0.0, 0.0)
    );
    assert!(scene.node("s1").unwrap().owner.is_none());
    assert_eq!(effects.len(), 2);
}

#[test]
fn draw_list_composes_transforms_and_skips_hidden_nodes() {
    let mut scene = scene_with_surface();
    let moved = PropsUpdate {
        transform: Some(Transform::translate(10.0, 20.0, 0.0)),
        ..PropsUpdate::default()
    };
    let hidden = PropsUpdate {
        visible: Some(false),
        ..PropsUpdate::default()
    };
    let create = |id: &str, props: PropsUpdate| Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props,
    };
    scene
        .apply(
            "wm",
            &[
                create("a", moved),
                create("hidden", hidden),
                attach("s1", "a"),
            ],
        )
        .unwrap();
    let list = scene.draw_list();
    let ids: Vec<&str> = list.iter().map(|p| p.node.id.as_str()).collect();
    assert_eq!(ids, ["a", "s1"]);
    assert_eq!(list[1].transform.translation_2d(), (10.0, 20.0));
}

#[test]
fn selectors_combine_conditions() {
    let mut scene = Scene::default();
    scene.add_surface(
        "s1",
        SurfaceInfo {
            app_id: Some("foot".into()),
            title: Some("make test".into()),
            ..SurfaceInfo::default()
        },
    );
    scene.add_surface("s2", SurfaceInfo::default());
    let sel: Selector = "kind:surface title~:test".parse().unwrap();
    let ids: Vec<&str> = scene.query(&sel).iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, ["s1"]);
    assert_eq!(scene.query(&"*".parse().unwrap()).len(), 3);
    assert!("colour:red".parse::<Selector>().is_err());
}

#[test]
fn commands_reject_unknown_fields() {
    let json = r#"[{"update": {"id": "a", "props": {"opacty": 0.5}}}]"#;
    assert!(serde_json::from_str::<Vec<Command>>(json).is_err());
    let json = r#"[{"update": {"id": "a", "props": {"opacity": 0.5}}}]"#;
    assert!(serde_json::from_str::<Vec<Command>>(json).is_ok());
}

/// As deep as the depth limit allows.
#[test]
fn deep_trees_do_not_overflow_the_stack() {
    let mut scene = Scene::default();
    let commands: Vec<Command> = (0..MAX_DEPTH)
        .map(|i| {
            let parent = if i == 0 {
                ROOT.to_owned()
            } else {
                format!("g{}", i - 1)
            };
            group(&format!("g{i}"), &parent)
        })
        .collect();
    scene.apply("wm", &commands).unwrap();
    assert_eq!(scene.draw_list().len(), MAX_DEPTH);
}

#[test]
fn disconnect_lists_each_surface_once() {
    let mut scene = scene_with_surface();
    scene
        .apply("wm", &[group("a", ROOT), attach("s1", "a")])
        .unwrap();
    assert_eq!(scene.disconnect("wm"), vec![Effect::Detached("s1".into())]);
}

#[test]
fn remove_reports_the_surfaces_it_detaches() {
    let mut scene = scene_with_surface();
    scene.apply("view", &[group("work", ROOT)]).unwrap();
    scene.apply("wm", &[attach("s1", "work")]).unwrap();
    let effects = scene
        .apply(
            "view",
            &[Command::Remove {
                id: "work".into(),
                to: None,
            }],
        )
        .unwrap();
    assert_eq!(effects, vec![Effect::Detached("s1".into())]);
}

#[test]
fn a_detached_surface_forgets_the_properties_of_its_old_owner() {
    let mut scene = scene_with_surface();
    let hide = Command::Update {
        id: "s1".into(),
        props: PropsUpdate {
            visible: Some(false),
            ..PropsUpdate::default()
        },
    };
    scene.apply("wm", &[attach("s1", ROOT), hide]).unwrap();
    scene.disconnect("wm");
    assert!(scene.node("s1").unwrap().props.visible);
}

#[test]
fn the_owner_moves_its_surface_instead_of_attaching_it_again() {
    let mut scene = scene_with_surface();
    scene
        .apply("wm", &[attach("s1", ROOT), group("g", ROOT)])
        .unwrap();
    let err = scene.apply("wm", &[attach("s1", "g")]).unwrap_err();
    assert_eq!(err.error, SceneError::Attached("s1".into()));
}

#[test]
fn color_belongs_to_rects() {
    let mut scene = Scene::default();
    let sized = PropsUpdate {
        size: Some([10.0, 10.0]),
        color: Some([1.0, 0.0, 0.0, 1.0]),
        ..PropsUpdate::default()
    };
    let create = |kind| Command::Create {
        id: "n".into(),
        kind,
        parent: ROOT.into(),
        props: sized.clone(),
    };
    let err = scene.apply("wm", &[create(NodeKind::Group)]).unwrap_err();
    assert_eq!(
        err.error,
        SceneError::WrongKind("n".into(), "rect, shader or text")
    );
    scene.apply("wm", &[create(NodeKind::Rect)]).unwrap();
}

#[test]
fn only_images_have_a_file_and_it_has_an_absolute_path() {
    let mut scene = Scene::default();
    let create = |id: &str, kind, image: &str| Command::Create {
        id: id.into(),
        kind,
        parent: ROOT.into(),
        props: PropsUpdate {
            image: Some(image.into()),
            slice: Some([4.0, 4.0, 4.0, 4.0]),
            ..PropsUpdate::default()
        },
    };
    let err = scene
        .apply("wm", &[create("r", NodeKind::Rect, "/a.png")])
        .unwrap_err();
    assert_eq!(err.error, SceneError::WrongKind("r".into(), "image"));
    let err = scene
        .apply("wm", &[create("i", NodeKind::Image, "a.png")])
        .unwrap_err();
    assert!(matches!(err.error, SceneError::Invalid(_)));
    scene
        .apply("wm", &[create("i", NodeKind::Image, "/a.png")])
        .unwrap();
    assert_eq!(
        scene.node("i").unwrap().props.image.as_deref(),
        Some("/a.png")
    );
}

fn create_text(id: &str, text: &str) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Text,
        parent: ROOT.into(),
        props: PropsUpdate {
            text: Some(text.into()),
            ..PropsUpdate::default()
        },
    }
}

#[test]
fn a_text_node_holds_text_family_size_and_color() {
    let mut scene = Scene::default();
    scene
        .apply(
            "wm",
            &[Command::Create {
                id: "t".into(),
                kind: NodeKind::Text,
                parent: ROOT.into(),
                props: PropsUpdate {
                    text: Some("Grüße".into()),
                    family: Some("Noto Sans".into()),
                    font_size: Some(18.0),
                    max_width: Some(400.0),
                    color: Some([1.0, 1.0, 1.0, 1.0]),
                    ..PropsUpdate::default()
                },
            }],
        )
        .unwrap();
    let props = &scene.node("t").unwrap().props;
    assert_eq!(props.text.as_deref(), Some("Grüße"));
    assert_eq!(props.family.as_deref(), Some("Noto Sans"));
    assert_eq!(props.font_size, Some(18.0));
    assert_eq!(props.max_width, Some(400.0));
    assert_eq!(props.color, Some([1.0, 1.0, 1.0, 1.0]));
}

#[test]
fn a_text_node_needs_text_at_create() {
    let mut scene = Scene::default();
    let err = scene
        .apply(
            "wm",
            &[Command::Create {
                id: "t".into(),
                kind: NodeKind::Text,
                parent: ROOT.into(),
                props: PropsUpdate::default(),
            }],
        )
        .unwrap_err();
    assert!(matches!(err.error, SceneError::Invalid(_)));
    scene.apply("wm", &[create_text("t", "hi")]).unwrap();
}

#[test]
fn text_properties_only_belong_to_text_nodes() {
    let mut scene = Scene::default();
    let with_text = |id: &str, kind| Command::Create {
        id: id.into(),
        kind,
        parent: ROOT.into(),
        props: PropsUpdate {
            text: Some("hi".into()),
            font_size: Some(12.0),
            ..PropsUpdate::default()
        },
    };
    let err = scene
        .apply("wm", &[with_text("r", NodeKind::Rect)])
        .unwrap_err();
    assert_eq!(err.error, SceneError::WrongKind("r".into(), "text"));
    let err = scene
        .apply("wm", &[with_text("g", NodeKind::Group)])
        .unwrap_err();
    assert_eq!(err.error, SceneError::WrongKind("g".into(), "text"));
    scene.apply("wm", &[create_text("t", "hi")]).unwrap();
    let err = scene
        .apply(
            "wm",
            &[Command::Update {
                id: "t".into(),
                props: PropsUpdate {
                    size: Some([10.0, 10.0]),
                    ..PropsUpdate::default()
                },
            }],
        )
        .unwrap_err();
    assert_eq!(
        err.error,
        SceneError::WrongKind("t".into(), "group, rect, image or shader")
    );
    let err = scene
        .apply(
            "wm",
            &[
                create_text("t2", "hi"),
                Command::Update {
                    id: "t2".into(),
                    props: PropsUpdate {
                        font_size: Some(-1.0),
                        ..PropsUpdate::default()
                    },
                },
            ],
        )
        .unwrap_err();
    assert_eq!(err.index, 1);
    assert!(matches!(err.error, SceneError::Invalid(_)));
}

#[test]
fn an_update_replaces_the_text_and_the_font() {
    let mut scene = Scene::default();
    scene.apply("wm", &[create_text("t", "hi")]).unwrap();
    scene
        .apply(
            "wm",
            &[Command::Update {
                id: "t".into(),
                props: PropsUpdate {
                    text: Some("bye".into()),
                    family: Some("Mono".into()),
                    font_size: Some(24.0),
                    max_width: Some(100.0),
                    ..PropsUpdate::default()
                },
            }],
        )
        .unwrap();
    let props = &scene.node("t").unwrap().props;
    assert_eq!(props.text.as_deref(), Some("bye"));
    assert_eq!(props.family.as_deref(), Some("Mono"));
    assert_eq!(
        (props.font_size, props.max_width),
        (Some(24.0), Some(100.0))
    );
}

#[test]
fn the_text_of_a_text_node_stays_within_its_limit() {
    let mut scene = Scene::default();
    let long = "a".repeat(4097);
    let err = scene
        .apply(
            "wm",
            &[Command::Create {
                id: "t".into(),
                kind: NodeKind::Text,
                parent: ROOT.into(),
                props: PropsUpdate {
                    text: Some(long),
                    ..PropsUpdate::default()
                },
            }],
        )
        .unwrap_err();
    assert!(matches!(err.error, SceneError::Invalid(_)));
}

#[test]
fn a_font_size_stays_between_1_and_1024() {
    for font_size in [0.0, 1e-30, 1025.0] {
        let mut scene = Scene::default();
        let err = scene
            .apply(
                "wm",
                &[Command::Create {
                    id: "t".into(),
                    kind: NodeKind::Text,
                    parent: ROOT.into(),
                    props: PropsUpdate {
                        text: Some("Hi".into()),
                        font_size: Some(font_size),
                        ..PropsUpdate::default()
                    },
                }],
            )
            .unwrap_err();
        assert!(matches!(err.error, SceneError::Invalid(_)), "{font_size}");
    }
}

/// A text node with these props, as a create.
fn create_styled(props: PropsUpdate) -> Command {
    Command::Create {
        id: "t".into(),
        kind: NodeKind::Text,
        parent: ROOT.into(),
        props: PropsUpdate {
            text: Some("Hi".into()),
            ..props
        },
    }
}

#[test]
fn an_update_sets_the_type_of_a_text_node() {
    let mut scene = Scene::default();
    scene.apply("wm", &[create_text("t", "hi")]).unwrap();
    let features: BTreeMap<String, u32> = [("smcp".into(), 1), ("onum".into(), 1)].into();
    let update = PropsUpdate {
        line_height: Some(1.5),
        weight: Some(300),
        style: Some(FontStyle::Italic),
        letter_spacing: Some(0.1),
        features: Some(features.clone()),
        ..PropsUpdate::default()
    };
    let update = Command::Update {
        id: "t".into(),
        props: update,
    };
    scene.apply("wm", &[update]).unwrap();
    let props = &scene.node("t").unwrap().props;
    assert_eq!(
        (props.line_height, props.weight, props.style),
        (Some(1.5), Some(300), Some(FontStyle::Italic))
    );
    assert_eq!(props.letter_spacing, Some(0.1));
    assert_eq!(props.features, features);
}

#[test]
fn the_type_of_text_stays_within_its_ranges() {
    let feature = |tag: &str| Some([(tag.to_owned(), 1)].into());
    let many = Some((0..33).map(|i| (format!("ss{i:02}"), 1)).collect());
    let wrong = [
        PropsUpdate {
            line_height: Some(0.0),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            line_height: Some(11.0),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            weight: Some(0),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            weight: Some(1001),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            letter_spacing: Some(-1.5),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            letter_spacing: Some(f64::NAN),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            features: feature("smallcaps"),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            features: feature("sm\u{e9}"),
            ..PropsUpdate::default()
        },
        PropsUpdate {
            features: many,
            ..PropsUpdate::default()
        },
    ];
    for props in wrong {
        let err = Scene::default()
            .apply("wm", &[create_styled(props.clone())])
            .unwrap_err();
        assert!(matches!(err.error, SceneError::Invalid(_)), "{props:?}");
    }
    let rect = Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate {
            weight: Some(700),
            ..PropsUpdate::default()
        },
    };
    let err = Scene::default().apply("wm", &[rect]).unwrap_err();
    assert_eq!(err.error, SceneError::WrongKind("r".into(), "text"));
}

#[test]
fn selector_values_can_hold_spaces_in_quotes() {
    let mut scene = Scene::default();
    scene.add_surface(
        "s1",
        SurfaceInfo {
            title: Some("make test".into()),
            ..SurfaceInfo::default()
        },
    );
    let sel: Selector = r#"kind:surface title:"make test""#.parse().unwrap();
    assert_eq!(scene.query(&sel).len(), 1);
    assert!(r#"title:"open"#.parse::<Selector>().is_err());
}

#[test]
fn invalid_sizes_and_transforms_are_rejected() {
    let mut scene = scene_with_surface();
    scene.apply("wm", &[attach("s1", ROOT)]).unwrap();
    let configure = Command::Configure {
        surface: "s1".into(),
        size: Some([-5, 10]),
        states: vec![],
    };
    let rect = |props| Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props,
    };
    let negative = PropsUpdate {
        size: Some([-1.0, 10.0]),
        ..PropsUpdate::default()
    };
    let infinite = PropsUpdate {
        transform: Some(Transform::translate(f64::INFINITY, 0.0, 0.0)),
        ..PropsUpdate::default()
    };
    for command in [configure, rect(negative), rect(infinite)] {
        let err = scene.apply("wm", &[command]).unwrap_err();
        assert!(matches!(err.error, SceneError::Invalid(_)), "{err}");
    }
}

#[test]
fn surface_ids_are_reserved_for_surfaces() {
    let mut scene = Scene::default();
    let err = scene.apply("wm", &[group("s7", ROOT)]).unwrap_err();
    assert!(matches!(err.error, SceneError::Invalid(_)), "{err}");
    for id in ["s", "sx", "s1a", "work"] {
        scene.apply("wm", &[group(id, ROOT)]).unwrap();
    }
}

/// Neither surfaces nor the root count.
#[test]
fn the_scene_has_a_node_limit() {
    let mut scene = Scene::default();
    let groups = |range: std::ops::Range<usize>| -> Vec<Command> {
        range.map(|i| group(&format!("g{i}"), ROOT)).collect()
    };
    for i in 1..=10 {
        scene.add_surface(&format!("s{i}"), SurfaceInfo::default());
    }
    scene.apply("wm", &groups(0..MAX_NODES)).unwrap();
    let err = scene
        .apply("wm", &groups(MAX_NODES..MAX_NODES + 1))
        .unwrap_err();
    assert!(matches!(err.error, SceneError::Limit(_)), "{err}");
}

/// A chain of 5000 nested groups stalled the core for 10 s (W12).
///
/// A subtree moves only where all of it fits.
#[test]
fn the_scene_has_a_depth_limit() {
    let mut scene = Scene::default();
    let chain: Vec<Command> = (0..MAX_DEPTH)
        .map(|i| {
            group(
                &format!("g{i}"),
                &if i == 0 {
                    ROOT.into()
                } else {
                    format!("g{}", i - 1)
                },
            )
        })
        .collect();
    scene.apply("wm", &chain).unwrap();
    let last = format!("g{}", MAX_DEPTH - 1);
    let err = scene.apply("wm", &[group("deep", &last)]).unwrap_err();
    assert!(matches!(err.error, SceneError::Limit(_)), "{err}");
    scene
        .apply("wm", &[group("a", ROOT), group("b", "a")])
        .unwrap();
    let deep = Command::Move {
        id: "a".into(),
        parent: Some(format!("g{}", MAX_DEPTH - 2)),
        index: None,
    };
    assert!(scene.apply("wm", &[deep]).is_err());
    let fits = Command::Move {
        id: "a".into(),
        parent: Some(format!("g{}", MAX_DEPTH - 3)),
        index: None,
    };
    scene.apply("wm", &[fits]).unwrap();
}

fn camera(output: &str, transform: Option<Transform>) -> Command {
    Command::Camera {
        output: output.into(),
        transform,
        duration: None,
        easing: Easing::Linear,
    }
}

fn camera_move(output: &str, transform: Option<Transform>, duration: f64) -> Command {
    Command::Camera {
        output: output.into(),
        transform,
        duration: Some(duration),
        easing: Easing::Linear,
    }
}

/// A new move starts in the middle, here back to the default camera.
#[test]
fn a_camera_moves_from_where_it_is_and_tells_its_end() {
    let mut scene = Scene::default();
    scene.set_default_camera("DP-1", Transform::translate(-1920.0, 0.0, 0.0));
    let pan = Transform::translate(-2920.0, 0.0, 0.0);
    scene
        .apply("wm", &[camera_move("DP-1", Some(pan), 100.0)])
        .unwrap();
    assert!(scene.animating());
    assert_eq!(scene.camera("DP-1"), Some(&pan), "the target");
    let x = |scene: &Scene| scene.current_camera("DP-1").map(|t| t.translation_2d().0);
    assert_eq!(x(&scene), Some(-1920.0));
    assert_eq!(scene.advance_cameras(50.0), Vec::<String>::new());
    assert_eq!(x(&scene), Some(-2420.0));
    scene
        .apply("wm", &[camera_move("DP-1", None, 100.0)])
        .unwrap();
    assert_eq!(x(&scene), Some(-2420.0));
    assert_eq!(scene.advance_cameras(100.0), vec!["DP-1".to_string()]);
    assert!(!scene.animating());
    assert_eq!(scene.current_camera("DP-1"), None);
}

#[test]
fn a_camera_move_needs_a_duration_up_to_a_minute_and_ends_with_its_owner() {
    let mut scene = Scene::default();
    scene.set_default_camera("DP-1", Transform::IDENTITY);
    let zoom = Transform::scale(2.0, 2.0, 1.0);
    for duration in [-1.0, f64::NAN, MAX_DURATION + 1.0] {
        let err = scene
            .apply("wm", &[camera_move("DP-1", Some(zoom), duration)])
            .unwrap_err();
        assert!(matches!(err.error, SceneError::Invalid(_)), "{err}");
    }
    scene
        .apply("wm", &[camera_move("DP-1", Some(zoom), 0.0)])
        .unwrap();
    assert!(!scene.animating(), "no duration, no move");
    scene
        .apply("wm", &[camera_move("DP-1", Some(zoom.then(&zoom)), 500.0)])
        .unwrap();
    assert!(scene.animating());
    scene.disconnect("wm");
    assert!(!scene.animating());
    assert_eq!(scene.current_camera("DP-1"), None);
}

#[test]
fn a_camera_belongs_to_the_client_that_sets_it_first() {
    let mut scene = Scene::default();
    scene.set_default_camera("DP-1", Transform::IDENTITY);
    let zoom = Transform::scale(2.0, 2.0, 1.0);
    let effects = scene.apply("wm", &[camera("DP-1", Some(zoom))]).unwrap();
    assert_eq!(effects, vec![Effect::Camera("DP-1".into())]);
    assert_eq!(scene.camera("DP-1"), Some(&zoom));
    let err = scene.apply("agent", &[camera("DP-1", None)]).unwrap_err();
    assert_eq!(
        err.error,
        SceneError::CameraOwner("DP-1".into(), "wm".into())
    );
    scene.apply("wm", &[camera("DP-1", None)]).unwrap();
    assert_eq!(scene.camera("DP-1"), None);
    scene.apply("agent", &[camera("DP-1", Some(zoom))]).unwrap();
}

#[test]
fn a_disconnect_restores_the_default_camera() {
    let mut scene = Scene::default();
    scene.set_default_camera("DP-1", Transform::IDENTITY);
    let pan = Transform::translate(-100.0, 0.0, 0.0);
    scene.apply("wm", &[camera("DP-1", Some(pan))]).unwrap();
    assert_eq!(scene.disconnect("wm"), vec![Effect::Camera("DP-1".into())]);
    assert_eq!(scene.camera("DP-1"), None);
    scene.apply("wm", &[camera("DP-1", Some(pan))]).unwrap();
    scene.reset([0.0, 0.0, 100.0, 100.0]);
    assert_eq!(scene.camera("DP-1"), None);
}

#[test]
fn a_camera_needs_a_positive_2d_scale() {
    let mut scene = Scene::default();
    scene.set_default_camera("DP-1", Transform::IDENTITY);
    let mut perspective = [0.0; 16];
    for i in [0, 5, 10, 15] {
        perspective[i] = 1.0;
    }
    perspective[11] = 0.5;
    let perspective: Transform =
        serde_json::from_value(serde_json::json!({ "matrix": perspective })).unwrap();
    for transform in [
        Transform::scale(0.0, 1.0, 1.0),
        Transform::scale(1e-9, 1e-9, 1.0),
        Transform::rotate_z(30.0),
        Transform::translate(f64::NAN, 0.0, 0.0),
        Transform::translate(1e12, 0.0, 0.0),
        perspective,
    ] {
        let err = scene
            .apply("wm", &[camera("DP-1", Some(transform))])
            .unwrap_err();
        assert!(matches!(err.error, SceneError::Invalid(_)), "{err}");
    }
}

#[test]
fn a_camera_ignores_the_z_axis() {
    let mut scene = Scene::default();
    scene.set_default_camera("DP-1", Transform::IDENTITY);
    let uniform: Transform = serde_json::from_value(serde_json::json!({"scale": 1.5})).unwrap();
    scene.apply("wm", &[camera("DP-1", Some(uniform))]).unwrap();
    assert_eq!(scene.camera("DP-1"), Some(&Transform::scale(1.5, 1.5, 1.0)));
    let lifted = Transform::translate(10.0, 0.0, 5.0);
    scene.apply("wm", &[camera("DP-1", Some(lifted))]).unwrap();
    assert_eq!(
        scene.camera("DP-1"),
        Some(&Transform::translate(10.0, 0.0, 0.0))
    );
}

/// A camera of a known output can still change.
#[test]
fn the_number_of_cameras_has_a_limit() {
    let mut scene = Scene::default();
    let pan = Some(Transform::translate(-10.0, 0.0, 0.0));
    for i in 0..MAX_CAMERAS {
        scene.set_default_camera(&format!("out-{i}"), Transform::IDENTITY);
    }
    scene.set_default_camera("one-more", Transform::IDENTITY);
    let cameras: Vec<Command> = (0..MAX_CAMERAS)
        .map(|i| camera(&format!("out-{i}"), pan))
        .collect();
    scene.apply("wm", &cameras).unwrap();
    scene
        .apply("wm", &[camera("out-0", None), camera("out-0", pan)])
        .unwrap();
    let err = scene.apply("wm", &[camera("one-more", pan)]).unwrap_err();
    assert!(matches!(err.error, SceneError::Limit(_)), "{err}");
}

#[test]
fn a_camera_needs_an_output_that_the_core_knows() {
    let mut scene = Scene::default();
    let pan = Some(Transform::translate(-10.0, 0.0, 0.0));
    let err = scene.apply("bad", &[camera("HDMI-1", pan)]).unwrap_err();
    assert_eq!(
        err.error,
        SceneError::Invalid("there is no output \"HDMI-1\"".into())
    );
    scene.apply("bad", &[camera("HDMI-1", None)]).unwrap();
    scene.set_default_camera("HDMI-1", Transform::IDENTITY);
    scene.apply("wm", &[camera("HDMI-1", pan)]).unwrap();
}

#[test]
fn a_request_event_names_the_request() {
    let event = Event::SurfaceRequested {
        surface: "s1".into(),
        request: SurfaceRequest::Fullscreen,
        output: None,
        asked: false,
    };
    assert_eq!(
        serde_json::to_value(&event).unwrap(),
        serde_json::json!({"event": "surface.requested", "surface": "s1", "request": "fullscreen"})
    );
}

#[test]
fn an_animation_moves_a_node_and_ends_with_the_targets() {
    let mut scene = Scene::default();
    let rect = Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    let animate = |x: f64, duration: f64| Command::Animate {
        id: "r".into(),
        props: PropsUpdate {
            transform: Some(Transform::translate(x, 0.0, 0.0)),
            visible: Some(false),
            ..PropsUpdate::default()
        },
        duration,
        easing: Easing::Linear,
    };
    scene.apply("wm", &[rect, animate(100.0, 200.0)]).unwrap();
    assert!(scene.animating());
    assert_eq!(scene.advance(100.0), Vec::<String>::new());
    let props = &scene.node("r").unwrap().props;
    assert_eq!(props.transform.translation_2d(), (50.0, 0.0));
    assert!(props.visible);
    assert_eq!(scene.advance(150.0), vec!["r".to_string()]);
    let props = &scene.node("r").unwrap().props;
    assert_eq!(props.transform.translation_2d(), (100.0, 0.0));
    assert!(!props.visible);
    assert!(!scene.animating());
}

#[test]
fn an_animation_needs_a_duration_up_to_a_minute_and_the_owner() {
    let mut scene = Scene::default();
    let rect = Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    scene.apply("wm", &[rect]).unwrap();
    let animate = |duration: f64| Command::Animate {
        id: "r".into(),
        props: PropsUpdate::default(),
        duration,
        easing: Easing::Linear,
    };
    for duration in [-1.0, 60_001.0, f64::NAN] {
        let err = scene.apply("wm", &[animate(duration)]).unwrap_err();
        assert!(matches!(err.error, SceneError::Invalid(_)));
    }
    let err = scene.apply("other", &[animate(10.0)]).unwrap_err();
    assert!(matches!(err.error, SceneError::NotOwner(..)));
}

#[test]
fn an_update_or_a_removal_ends_an_animation() {
    let mut scene = Scene::default();
    let rect = Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    let animate = Command::Animate {
        id: "r".into(),
        props: PropsUpdate {
            opacity: Some(0.0),
            ..PropsUpdate::default()
        },
        duration: 100.0,
        easing: Easing::EaseOut,
    };
    let update = Command::Update {
        id: "r".into(),
        props: PropsUpdate::default(),
    };
    scene.apply("wm", &[rect, animate.clone(), update]).unwrap();
    assert!(!scene.animating());
    scene.apply("wm", &[animate]).unwrap();
    scene
        .apply(
            "wm",
            &[Command::Remove {
                id: "r".into(),
                to: None,
            }],
        )
        .unwrap();
    assert!(!scene.animating());
    assert_eq!(scene.advance(200.0), Vec::<String>::new());
}

/// The first visit of the terminal page of mc: the note of its program came
/// during the fade and left the page at an eighth of its opacity.
#[test]
fn a_note_on_a_node_lets_its_animation_go_on() {
    let mut scene = Scene::default();
    let group = Command::Create {
        id: "g".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            opacity: Some(0.0),
            ..PropsUpdate::default()
        },
    };
    let fade = Command::Animate {
        id: "g".into(),
        props: PropsUpdate {
            opacity: Some(1.0),
            ..PropsUpdate::default()
        },
        duration: 250.0,
        easing: Easing::Linear,
    };
    scene.apply("wm", &[group, fade]).unwrap();
    scene.advance(50.0);
    let note = Command::Update {
        id: "g".into(),
        props: PropsUpdate {
            meta: Some([("app".into(), "17".into())].into()),
            ..PropsUpdate::default()
        },
    };
    scene.apply("wm", &[note]).unwrap();
    assert_eq!(scene.advance(300.0), ["g"]);
    let props = &scene.node("g").unwrap().props;
    assert!((props.opacity - 1.0).abs() < 1e-9, "{}", props.opacity);
    assert_eq!(props.meta["app"], "17");
}

#[test]
fn a_node_reads_back_from_its_json() {
    let mut scene = Scene::default();
    let rect = Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    scene.apply("wm", &[rect]).unwrap();
    let node = scene.node("r").unwrap();
    let json = serde_json::to_value(node).unwrap();
    let back: crate::Node = serde_json::from_value(json).unwrap();
    assert_eq!(&back, node);
}

#[test]
fn dropped_effects_stay_gone_during_an_animation() {
    let mut scene = Scene::default();
    let rect = Command::Create {
        id: "r".into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate {
            size: Some([10.0, 10.0]),
            mesh: Some(crate::Mesh::flat(1, 1, [10.0, 10.0])),
            ..PropsUpdate::default()
        },
    };
    let fade = Command::Animate {
        id: "r".into(),
        props: PropsUpdate {
            opacity: Some(0.0),
            ..PropsUpdate::default()
        },
        duration: 1000.0,
        easing: Easing::Linear,
    };
    scene.apply("wm", &[rect, fade]).unwrap();
    assert!(
        !scene.drop_effects("panel"),
        "only the effects of the owner"
    );
    assert!(scene.drop_effects("wm"));
    scene.advance(100.0);
    assert!(scene.node("r").unwrap().props.mesh.is_none());
    assert!(!scene.drop_effects("wm"));
}

/// A create command from JSON props.
fn create(id: &str, kind: &str, props: &serde_json::Value) -> Command {
    serde_json::from_value(serde_json::json!({
        "create": {"id": id, "kind": kind, "parent": ROOT, "props": props}
    }))
    .unwrap()
}

#[test]
fn a_rounded_rect_with_a_border_is_a_layer() {
    let mut scene = Scene::default();
    let props = serde_json::json!({
        "size": [100, 40], "color": [1, 1, 1, 1], "radius": 8,
        "border": {"width": 2, "color": [0, 0, 0, 1]}
    });
    scene
        .apply("wm", &[create("button", "rect", &props)])
        .unwrap();
    let node = scene.node("button").unwrap();
    assert!(node.is_layer());
    assert!((node.props.radius - 8.0).abs() < f64::EPSILON);
    let remove: Command = serde_json::from_value(serde_json::json!({
        "update": {"id": "button", "props": {"border": null, "radius": 0}}
    }))
    .unwrap();
    scene.apply("wm", &[remove]).unwrap();
    let node = scene.node("button").unwrap();
    assert!(node.props.border.is_none());
    assert!(!node.is_layer());
}

/// A border without a color does not even parse.
#[test]
fn corners_belong_to_rects_and_shaders_to_shader_nodes() {
    let mut scene = Scene::default();
    for (kind, props) in [
        ("group", serde_json::json!({"radius": 4})),
        ("rect", serde_json::json!({"shader": "/x.frag"})),
        ("rect", serde_json::json!({"radius": -1})),
        ("rect", serde_json::json!({"border": {"width": 1}})),
        ("shader", serde_json::json!({"size": [10, 10]})),
        ("shader", serde_json::json!({"shader": "x.frag"})),
    ] {
        let command: Result<Command, _> = serde_json::from_value(serde_json::json!({
            "create": {"id": "n", "kind": kind, "parent": ROOT, "props": props}
        }));
        if let Ok(command) = command {
            assert!(scene.apply("wm", &[command]).is_err(), "{kind} {props}");
        }
    }
}

#[test]
fn a_shader_node_reads_other_nodes_but_not_itself() {
    let mut scene = Scene::default();
    let props = serde_json::json!({
        "size": [100, 100], "shader": "/s.frag",
        "uniforms": {"strength": 0.5, "picture": {"node": "other"}}
    });
    scene
        .apply("wm", &[create("glow", "shader", &props)])
        .unwrap();
    assert!(scene.node("glow").unwrap().is_layer());
    let own = serde_json::json!({
        "size": [1, 1], "shader": "/s.frag", "uniforms": {"me": {"node": "me"}}
    });
    assert!(scene.apply("wm", &[create("me", "shader", &own)]).is_err());
    let effect = serde_json::json!({
        "size": [1, 1], "effects": [{"shader": "/e.frag", "uniforms": {"t": {"node": "glow"}}}]
    });
    assert!(scene.apply("wm", &[create("e", "group", &effect)]).is_err());
}

#[test]
fn only_a_shader_node_takes_the_snapshot_flag() {
    let mut scene = Scene::default();
    let props = serde_json::json!({
        "size": [100, 100], "shader": "/s.frag", "snapshot": true,
        "uniforms": {"picture": {"node": "other"}}
    });
    scene
        .apply("fx", &[create("shot", "shader", &props)])
        .unwrap();
    let json = serde_json::to_value(&scene.node("shot").unwrap().props).unwrap();
    assert_eq!(json["snapshot"], true);
    let off: Command = serde_json::from_value(serde_json::json!({
        "update": {"id": "shot", "props": {"snapshot": false}}
    }))
    .unwrap();
    scene.apply("fx", &[off]).unwrap();
    let json = serde_json::to_value(&scene.node("shot").unwrap().props).unwrap();
    assert!(
        json.get("snapshot").is_none(),
        "false stays out of the JSON"
    );
    let group = serde_json::json!({"size": [1, 1], "snapshot": true});
    assert!(scene.apply("fx", &[create("g", "group", &group)]).is_err());
}

#[test]
fn a_clip_needs_no_surface_and_makes_a_layer() {
    let mut scene = scene_with_surface();
    let clip = serde_json::json!({"size": [50, 50], "clip": {"radius": 10}});
    scene.apply("wm", &[create("box", "group", &clip)]).unwrap();
    assert!(scene.node("box").unwrap().is_layer());
    let on_surface: Command = serde_json::from_value(serde_json::json!({
        "update": {"id": "s1", "props": {"clip": {}}}
    }))
    .unwrap();
    scene.apply("wm", &[attach("s1", "box")]).unwrap();
    assert!(scene.apply("wm", &[on_surface]).is_err());
}

#[test]
fn the_watchdog_weighs_the_visible_nodes_of_each_owner() {
    let mut scene = Scene::default();
    let plain = serde_json::json!({"size": [10, 10], "color": [1, 1, 1, 1]});
    let round = serde_json::json!({"size": [10, 10], "color": [1, 1, 1, 1], "radius": 4});
    let effect = serde_json::json!({"size": [10, 10], "effects": [{"shader": "/e.frag"}]});
    let hidden = serde_json::json!({"size": [10, 10], "visible": false});
    scene.apply("wm", &[create("a", "rect", &plain)]).unwrap();
    scene.apply("wm", &[create("b", "rect", &hidden)]).unwrap();
    scene
        .apply("panel", &[create("c", "rect", &round)])
        .unwrap();
    scene
        .apply("loader", &[create("d", "group", &effect)])
        .unwrap();
    let load = scene.load_by_owner("out");
    assert_eq!(load.get("wm"), Some(&1), "a hidden node costs nothing");
    assert_eq!(load.get("panel"), Some(&26));
    assert_eq!(load.get("loader"), Some(&51));
}

#[test]
fn the_watchdog_takes_the_shader_of_a_shader_node() {
    let mut scene = Scene::default();
    let props = serde_json::json!({"size": [10, 10], "shader": "/s.frag"});
    scene.apply("wm", &[create("s", "shader", &props)]).unwrap();
    assert!(scene.drop_effects("wm"));
    assert!(scene.node("s").unwrap().props.shader.is_none());
}

/// A child of `parent` from JSON props.
fn create_in(id: &str, kind: &str, parent: &str, props: &serde_json::Value) -> Command {
    serde_json::from_value(serde_json::json!({
        "create": {"id": id, "kind": kind, "parent": parent, "props": props}
    }))
    .unwrap()
}

#[test]
fn the_watchdog_counts_planes_and_keeps_the_perspective() {
    let mut scene = Scene::default();
    let space = serde_json::json!({"size": [100, 100], "perspective": 500});
    let turned = serde_json::json!({"size": [10, 10], "color": [1, 1, 1, 1],
        "transform": {"rotate": 30}});
    let deep = serde_json::json!({"size": [10, 10], "color": [1, 1, 1, 1],
        "transform": {"translate": [0, 0, 100]}});
    scene
        .apply(
            "wm",
            &[
                create("space", "group", &space),
                create_in("deep", "rect", "space", &deep),
                create(
                    "spin",
                    "group",
                    &serde_json::json!({"transform": {"rotate": 30}}),
                ),
                create_in("t", "text", "spin", &serde_json::json!({"text": "a"})),
                create("r", "rect", &turned),
            ],
        )
        .unwrap();
    let load = scene.load_by_owner("out");
    assert_eq!(load.get("wm"), Some(&(1 + 26 + 1 + 26 + 26)));
    assert!(
        !scene.drop_effects("wm"),
        "a perspective alone is nothing to drop"
    );
    assert_eq!(scene.node("space").unwrap().props.perspective, Some(500.0));
    assert_eq!(scene.load_by_owner("out").get("wm"), load.get("wm"));
}

#[test]
fn a_perspective_belongs_to_a_group_and_has_a_range() {
    let mut scene = Scene::default();
    for (kind, perspective) in [("rect", 100.0), ("group", 0.5), ("group", 2e6)] {
        let props = serde_json::json!({"size": [10, 10], "perspective": perspective});
        assert!(
            scene.apply("wm", &[create("n", kind, &props)]).is_err(),
            "{kind} {perspective}"
        );
    }
    let props = serde_json::json!({"size": [10, 10], "perspective": 1});
    scene.apply("wm", &[create("n", "group", &props)]).unwrap();
    let remove: Command = serde_json::from_value(serde_json::json!({
        "update": {"id": "n", "props": {"perspective": null}}
    }))
    .unwrap();
    scene.apply("wm", &[remove]).unwrap();
    assert_eq!(scene.node("n").unwrap().props.perspective, None);
}

#[test]
fn a_context_projects_its_descendants_in_the_draw_list() {
    let mut scene = Scene::default();
    let space = serde_json::json!({"size": [200, 100], "perspective": 400,
        "transform": {"translate": [10, 20]}});
    let deep = serde_json::json!({"size": [10, 10], "color": [1, 1, 1, 1],
        "transform": {"translate": [0, 0, 400]}});
    scene
        .apply(
            "wm",
            &[
                create("space", "group", &space),
                create_in("eye", "group", "space", &serde_json::json!({})),
                create_in("deep", "rect", "eye", &deep),
            ],
        )
        .unwrap();
    let list = scene.draw_list();
    let deep = list.iter().find(|p| p.node.id == "deep").unwrap();
    let m = deep.transform.matrix();
    let shown = |u: f64, v: f64| {
        let w = m[3] * u + m[7] * v + m[15];
        (
            (m[0] * u + m[4] * v + m[12]) / w,
            (m[1] * u + m[5] * v + m[13]) / w,
        )
    };
    for ((u, v), want) in [((0.0, 0.0), (60.0, 45.0)), ((10.0, 10.0), (65.0, 50.0))] {
        let got = shown(u, v);
        assert!(
            (got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9,
            "{got:?} != {want:?}"
        );
    }
    let hits = scene.hit_list(ROOT);
    assert_eq!(
        hits.iter().map(|p| p.node.id.as_str()).collect::<Vec<_>>(),
        ["space"],
        "the hit list stops at a context"
    );
    assert_eq!(scene.layer_list(ROOT).len(), 1);
}

/// Another client only asks the window manager for the focus (D31),
/// but after it cleared the focus, it gives it back, once. A focus that
/// the user gave elsewhere since ends the return, and so does a focus
/// that the window manager gave elsewhere since. A transaction that
/// focuses an own surface and clears the focus gives it back to that
/// surface; so does the end of the client.
#[test]
fn a_client_that_cleared_the_focus_gives_it_back() {
    let mut scene = scene_with_surface();
    scene
        .apply(
            "wm",
            &[Command::Attach {
                surface: "s1".into(),
                parent: ROOT.into(),
            }],
        )
        .unwrap();
    scene.set_focused(Some("s1"));
    let focus = |surface: Option<&str>| Command::Focus {
        surface: surface.map(Into::into),
    };
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    assert_eq!(scene.focused_surface(), Some("s1"), "a request");
    scene.apply("walk", &[focus(None)]).unwrap();
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    assert_eq!(
        scene.focused_surface(),
        Some("s1"),
        "the focus after the return is a request"
    );
    scene.apply("walk", &[focus(None)]).unwrap();
    scene.set_focused(Some("s2"));
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    assert_eq!(scene.focused_surface(), Some("s2"), "a request");
    scene.add_surface("s2", SurfaceInfo::default());
    scene
        .apply("wm", &[attach("s2", ROOT), focus(Some("s1"))])
        .unwrap();
    scene.apply("walk", &[focus(None)]).unwrap();
    scene.apply("wm", &[focus(Some("s2"))]).unwrap();
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    assert_eq!(scene.focused_surface(), Some("s2"), "a request");
    scene.add_surface("s5", SurfaceInfo::default());
    scene
        .apply(
            "walk",
            &[Command::Attach {
                surface: "s5".into(),
                parent: ROOT.into(),
            }],
        )
        .unwrap();
    scene.set_focused(Some("s1"));
    scene
        .apply("walk", &[focus(Some("s5")), focus(None)])
        .unwrap();
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    assert_eq!(scene.focused_surface(), None, "a request");
    scene.apply("walk", &[focus(Some("s5"))]).unwrap();
    scene.set_focused(Some("s1"));
    scene.apply("walk", &[focus(None)]).unwrap();
    scene.disconnect("walk");
    scene.apply("walk", &[focus(Some("s1"))]).unwrap();
    assert_eq!(scene.focused_surface(), None, "a request");
}

#[test]
fn a_gone_surface_is_no_missing_node_of_the_client() {
    let mut scene = Scene::default();
    let focus = Command::Focus {
        surface: Some("s7".into()),
    };
    assert!(scene.apply("wm", &[focus]).unwrap_err().is_gone_surface());
    let remove = Command::Remove {
        id: "tiles".into(),
        to: None,
    };
    assert!(!scene.apply("wm", &[remove]).unwrap_err().is_gone_surface());
}

/// The overlay is no part of the scene of the cameras.
///
/// Clients cannot create or remove an overlay root.
///
/// The reset empties the overlay, and keeps it.
#[test]
fn an_overlay_root_holds_nodes_fixed_to_its_output() {
    let mut scene = Scene::default();
    scene.add_overlay("DP-1");
    let hud = Command::Create {
        id: "hud".into(),
        kind: NodeKind::Rect,
        parent: overlay_id("DP-1"),
        props: PropsUpdate {
            size: Some([100.0, 20.0]),
            transform: Some(Transform::translate(10.0, 5.0, 0.0)),
            ..PropsUpdate::default()
        },
    };
    scene.apply("agent", &[hud]).unwrap();
    assert!(scene.draw_list().iter().all(|p| p.node.id != "hud"));
    let overlay = scene.overlay_draw_list("DP-1");
    let placed = overlay.iter().find(|p| p.node.id == "hud").unwrap();
    assert_eq!(placed.transform.translation_2d(), (10.0, 5.0));
    let fake = Command::Create {
        id: overlay_id("HDMI-1"),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    assert!(scene.apply("agent", &[fake]).is_err());
    let remove = Command::Remove {
        id: overlay_id("DP-1"),
        to: None,
    };
    assert!(scene.apply("agent", &[remove]).is_err());
    scene.reset([0.0, 0.0, 100.0, 100.0]);
    assert_eq!(
        scene.node(&overlay_id("DP-1")).unwrap().children,
        Vec::<String>::new()
    );
}

#[test]
fn the_id_of_the_injection_mark_is_reserved_for_the_core() {
    let mut scene = Scene::default();
    scene.add_overlay("DP-1");
    let take = Command::Create {
        id: INJECTION.into(),
        kind: NodeKind::Rect,
        parent: overlay_id("DP-1"),
        props: PropsUpdate::default(),
    };
    assert!(scene.apply("agent", &[take]).is_err());
    scene.show_injection("DP-1", [1.0, 2.0]);
    assert_eq!(scene.node(INJECTION).unwrap().owner, None);
    assert_eq!(
        scene.node(&overlay_id("DP-1")).unwrap().children,
        vec![INJECTION.to_string()]
    );
    assert!(scene.remove_injection());
    assert!(scene.node(INJECTION).is_none());
}

/// Only the owner gives it back.
///
/// The focus of a surface and the removal of the node end it.
#[test]
fn a_client_gives_the_keyboard_to_its_own_node_until_a_surface_takes_it() {
    let mut scene = scene_with_surface();
    scene.apply("wm", &[attach("s1", ROOT)]).unwrap();
    scene.apply("xp", &[group("menu", ROOT)]).unwrap();
    let focus_node = |node: Option<&str>| Command::FocusNode {
        node: node.map(Into::into),
    };
    assert!(scene.apply("wm", &[focus_node(Some("menu"))]).is_err());
    assert!(scene.apply("wm", &[focus_node(Some("s1"))]).is_err());
    scene.apply("xp", &[focus_node(Some("menu"))]).unwrap();
    assert_eq!(scene.focused_node(), Some("menu"));
    assert_eq!(scene.focused_node_owner(), Some("xp"));
    scene.apply("wm", &[focus_node(None)]).unwrap();
    assert_eq!(scene.focused_node(), Some("menu"));
    scene.apply("xp", &[focus_node(None)]).unwrap();
    assert_eq!(scene.focused_node(), None);
    scene.apply("xp", &[focus_node(Some("menu"))]).unwrap();
    let focus = Command::Focus {
        surface: Some("s1".into()),
    };
    scene.apply("wm", &[focus]).unwrap();
    assert_eq!(scene.focused_node(), None);
    scene.apply("xp", &[focus_node(Some("menu"))]).unwrap();
    scene
        .apply(
            "xp",
            &[Command::Remove {
                id: "menu".into(),
                to: None,
            }],
        )
        .unwrap();
    assert_eq!(scene.focused_node(), None);
}

/// A page that its client builds anew: who has the keyboard keeps it, and
/// a client that does not know yet that it lost it takes it from nobody.
#[test]
fn a_node_built_anew_in_one_transaction_keeps_the_keyboard_it_has() {
    let mut scene = scene_with_surface();
    let focus_node = |node: Option<&str>| Command::FocusNode {
        node: node.map(Into::into),
    };
    let remove = || Command::Remove {
        id: "page".into(),
        to: None,
    };
    scene.apply("mc", &[group("page", ROOT)]).unwrap();
    scene.apply("mc", &[focus_node(Some("page"))]).unwrap();
    let anew = [remove(), group("page", ROOT)];
    scene.apply("mc", &anew).unwrap();
    assert_eq!(scene.focused_node(), Some("page"));
    scene.unfocus_node();
    scene.apply("mc", &anew).unwrap();
    assert_eq!(scene.focused_node(), None, "another one took it");
    scene.apply("mc", &[focus_node(Some("page"))]).unwrap();
    let dropped = [remove(), group("page", ROOT), focus_node(None)];
    scene.apply("mc", &dropped).unwrap();
    assert_eq!(scene.focused_node(), None, "its client gives it up");
}

fn set_meta(id: &str, meta: &[(&str, String)]) -> Command {
    Command::Update {
        id: id.into(),
        props: PropsUpdate {
            meta: Some(meta.iter().map(|(k, v)| ((*k).into(), v.clone())).collect()),
            ..PropsUpdate::default()
        },
    }
}

/// The core takes the words of a node however long they are: a question or a
/// chat of more than 1024 bytes was refused with its whole drawing.
#[test]
fn long_words_of_a_node_are_cut_to_the_limit() {
    let mut scene = Scene::default();
    scene.apply("c", &[group("g", ROOT)]).unwrap();
    for (words, whole) in [("ab".repeat(512), true), ("\u{e4}b".repeat(400), false)] {
        let meta = crate::text_meta(words.clone());
        assert_eq!(meta["text"] == words, whole);
        assert_eq!(meta["text"].ends_with('\u{2026}'), !whole);
        let props = PropsUpdate {
            meta: Some(meta),
            ..PropsUpdate::default()
        };
        let id = "g".into();
        scene.apply("c", &[Command::Update { id, props }]).unwrap();
    }
}

/// An empty value removes a key and makes room.
#[test]
fn the_meta_data_of_a_node_has_limits() {
    let mut scene = Scene::default();
    scene.apply("c", &[group("g", ROOT)]).unwrap();
    let error =
        |scene: &mut Scene, command: Command| scene.apply("c", &[command]).unwrap_err().error;
    let limits = SceneError::Invalid(
        "the meta data of \"g\" takes at most 32 keys, 1024 bytes per key or value \
         and 4096 bytes in all"
            .into(),
    );
    let long = "x".repeat(1025);
    assert_eq!(error(&mut scene, set_meta("g", &[("k", long)])), limits);
    let value = "x".repeat(1000);
    for i in 0..4 {
        let key = format!("k{i}");
        scene
            .apply("c", &[set_meta("g", &[(&key, value.clone())])])
            .unwrap();
    }
    assert_eq!(
        error(&mut scene, set_meta("g", &[("k4", value.clone())])),
        limits,
        "the updates add up"
    );
    scene
        .apply(
            "c",
            &[set_meta("g", &[("k0", String::new()), ("k4", value)])],
        )
        .unwrap();
    let many: Vec<(String, String)> = (0..33).map(|i| (format!("n{i}"), "v".into())).collect();
    let create = Command::Create {
        id: "h".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            meta: Some(many.into_iter().collect()),
            ..PropsUpdate::default()
        },
    };
    assert!(matches!(error(&mut scene, create), SceneError::Invalid(_)));
}

/// Only window managers receive windows (D55): a `remove` with `to`
/// needs a claim of `to`.
#[test]
fn a_remove_to_a_client_without_a_claim_is_refused() {
    let mut scene = scene_with_surface();
    scene.apply("a", &[attach("s1", ROOT)]).unwrap();
    let remove = || Command::Remove {
        id: "s1".into(),
        to: Some("b".into()),
    };
    let error = scene.apply("a", &[remove()]).unwrap_err().error;
    assert!(matches!(error, SceneError::Invalid(m) if m.contains("no claim")));
    let claim = Command::Create {
        id: "b".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([0.0, 0.0, 10.0, 10.0])),
            ..PropsUpdate::default()
        },
    };
    scene.apply("b", &[claim]).unwrap();
    scene.apply("a", &[remove()]).unwrap();
    assert_eq!(scene.node("s1").and_then(|n| n.to.as_deref()), Some("b"));
}

#[test]
fn the_smallest_claim_under_a_point_wins() {
    let mut scene = Scene::default();
    for (owner, claim) in [
        ("xp", [0.0, 0.0, 1280.0, 800.0]),
        ("tiling", [1280.0, 0.0, 1280.0, 800.0]),
        ("mc", [1280.0, 0.0, 640.0, 400.0]),
    ] {
        let create = Command::Create {
            id: owner.into(),
            kind: NodeKind::Group,
            parent: ROOT.into(),
            props: PropsUpdate {
                claim: Some(Some(claim)),
                ..PropsUpdate::default()
            },
        };
        scene.apply(owner, &[create]).unwrap();
    }
    let at = |point, me: &str| crate::claimant_at(scene.nodes(), point, |o| o != me);
    assert_eq!(at([1300.0, 10.0], "xp"), Some("mc"));
    assert_eq!(at([1300.0, 500.0], "xp"), Some("tiling"));
    assert_eq!(at([10.0, 10.0], "xp"), None);
    assert_eq!(at([10.0, 10.0], "tiling"), Some("xp"));
    assert_eq!(at([3000.0, 10.0], "xp"), None);
}

/// A free surface that no window manager takes shows at the root, and a
/// window manager can still attach it; an owned surface stays where it is.
#[test]
fn a_free_surface_placed_by_the_core_shows_and_stays_free_to_take() {
    let mut scene = scene_with_surface();
    scene.place_free("s1", [10.0, 20.0]);
    let node = scene.node("s1").unwrap();
    assert_eq!(
        (node.owner.as_deref(), node.parent.as_deref()),
        (None, Some(ROOT))
    );
    assert_eq!(node.props.transform, Transform::translate(10.0, 20.0, 0.0));
    assert_eq!(scene.draw_list().len(), 1, "it shows");
    (scene.apply("wm", &[group("a", ROOT), attach("s1", "a")])).unwrap();
    scene.place_free("s1", [0.0, 0.0]);
    assert_eq!(scene.node("s1").unwrap().parent.as_deref(), Some("a"));
}

fn plane_scene() -> Scene {
    let mut scene = Scene::default();
    let turn = serde_json::json!({"transform": {"rotate": 30}});
    let sized = serde_json::json!({"size": [100, 50], "transform": {"translate": [5, 5]}});
    let child = |id: &str, parent: &str, props: &serde_json::Value| -> Command {
        serde_json::from_value(serde_json::json!({
            "create": {"id": id, "kind": "rect", "parent": parent, "props": props}
        }))
        .unwrap()
    };
    let group = |id: &str, parent: &str, props: &serde_json::Value| -> Command {
        serde_json::from_value(serde_json::json!({
            "create": {"id": id, "kind": "group", "parent": parent, "props": props}
        }))
        .unwrap()
    };
    let leaf = serde_json::json!({"size": [10, 10]});
    scene
        .apply(
            "wm",
            &[
                group("turned", ROOT, &turn),
                group("plane", "turned", &sized),
                child("inside", "plane", &leaf),
                child("flat", ROOT, &leaf),
            ],
        )
        .unwrap();
    scene
}

#[test]
fn a_sized_node_under_a_rotated_group_is_a_plane_that_stops_the_lists() {
    let scene = plane_scene();
    let ids = |list: Vec<crate::Placed<'_>>| -> Vec<String> {
        list.iter().map(|p| p.node.id.clone()).collect()
    };
    assert_eq!(
        ids(scene.draw_list()),
        ["turned", "plane", "inside", "flat"]
    );
    assert_eq!(ids(scene.hit_list(ROOT)), ["turned", "plane", "flat"]);
    assert_eq!(ids(scene.layer_list(ROOT)), ["turned", "plane", "flat"]);
    let inner = scene.hit_list("plane");
    assert_eq!(ids(inner.clone()), ["plane", "inside"]);
    assert_eq!(inner[1].transform, Transform::IDENTITY);
    assert_eq!(ids(scene.layer_list("plane")), ["plane", "inside"]);
}

#[test]
fn without_planes_the_hit_list_is_the_draw_list() {
    let mut scene = scene_with_surface();
    let layer = serde_json::json!({"size": [50, 50], "radius": 4, "color": [1, 1, 1, 1],
        "transform": {"translate": [3, 4], "scale": 2}});
    let clipped = serde_json::json!({"size": [30, 30], "clip": {"radius": 2},
        "transform": {"translate": [1, 1], "scale": 0.5}});
    let inner = serde_json::json!({"size": [5, 5], "transform": {"scale": 0.5}});
    let nested: Command = serde_json::from_value(serde_json::json!({
        "create": {"id": "inner", "kind": "rect", "parent": "clipped", "props": inner}
    }))
    .unwrap();
    scene
        .apply(
            "wm",
            &[
                create("layer", "rect", &layer),
                create("clipped", "group", &clipped),
                nested,
                attach("s1", ROOT),
            ],
        )
        .unwrap();
    assert!(scene.node("clipped").unwrap().is_layer());
    assert_eq!(scene.hit_list(ROOT), scene.draw_list());
    assert_ne!(scene.layer_list(ROOT), scene.draw_list());
}

/// The drag goes only with the window: a `give_grab` needs a `remove` of
/// the same surface to the same client before it in its transaction.
#[test]
fn a_drag_goes_only_with_a_window_given_in_the_same_transaction() {
    let mut scene = Scene::default();
    scene.add_surface("s1", SurfaceInfo::default());
    let claim = |id: &str| Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([0.0, 0.0, 10.0, 10.0])),
            ..PropsUpdate::default()
        },
    };
    scene.apply("a", &[claim("a"), attach("s1", "a")]).unwrap();
    scene.apply("b", &[claim("b")]).unwrap();
    let grab = |to: &str| Command::GiveGrab {
        surface: "s1".into(),
        to: to.into(),
        point: [1.0, 2.0],
        velocity: [0.0; 2],
        wobble: None,
    };
    let remove = Command::Remove {
        id: "s1".into(),
        to: Some("b".into()),
    };
    assert!(scene.check("a", &[grab("b")]).is_err(), "no remove");
    assert!(scene.check("b", &[grab("b")]).is_err(), "not the giver");
    let other = [remove.clone(), grab("a")];
    assert!(scene.check("a", &other).is_err(), "another receiver");
    let effects = scene.apply("a", &[remove, grab("b")]).unwrap();
    let given = matches!(effects.last(),
        Some(Effect::GrabGiven { to, from, .. }) if to == "b" && from == "a");
    assert!(given, "{effects:?}");
}

/// The backdrop of a node as JSON; `null` without one.
fn backdrop_of(scene: &Scene, id: &str) -> serde_json::Value {
    serde_json::to_value(scene.node(id).unwrap()).unwrap()["backdrop"].clone()
}

#[test]
fn a_backdrop_belongs_to_rects_and_blurs_at_least_two_pixels() {
    let mut scene = Scene::default();
    let glass = serde_json::json!({"size": [100, 40], "color": [1, 1, 1, 0.3],
        "backdrop": {"blur": 24, "saturation": 1.6}});
    scene
        .apply("wm", &[create("glass", "rect", &glass)])
        .unwrap();
    assert_eq!(
        backdrop_of(&scene, "glass"),
        serde_json::json!({"blur": 24.0, "saturation": 1.6})
    );
    assert!(
        !scene.node("glass").unwrap().is_layer(),
        "a plain rect stays flat"
    );
    let plain = serde_json::json!({"size": [10, 10], "backdrop": {"blur": 8}});
    scene
        .apply("wm", &[create("plain", "rect", &plain)])
        .unwrap();
    assert_eq!(
        backdrop_of(&scene, "plain")["saturation"],
        1.0,
        "1 by default"
    );
    for (kind, props) in [
        (
            "group",
            serde_json::json!({"size": [10, 10], "backdrop": {"blur": 8}}),
        ),
        ("rect", serde_json::json!({"backdrop": {"blur": 1}})),
        ("rect", serde_json::json!({"backdrop": {"blur": 200}})),
        (
            "rect",
            serde_json::json!({"backdrop": {"blur": 8, "saturation": -1}}),
        ),
        (
            "rect",
            serde_json::json!({"backdrop": {"blur": 8, "saturation": 9}}),
        ),
    ] {
        let command: Command = serde_json::from_value(serde_json::json!({
            "create": {"id": "n", "kind": kind, "parent": ROOT, "props": props}
        }))
        .unwrap();
        assert!(scene.apply("wm", &[command]).is_err(), "{kind} {props}");
    }
    let remove: Command = serde_json::from_value(serde_json::json!({
        "update": {"id": "glass", "props": {"backdrop": null}}
    }))
    .unwrap();
    scene.apply("wm", &[remove]).unwrap();
    assert!(backdrop_of(&scene, "glass").is_null());
}

#[test]
fn the_watchdog_turns_a_backdrop_into_its_plain_tint() {
    let mut scene = Scene::default();
    let glass = serde_json::json!({"size": [100, 40], "color": [1, 1, 1, 0.6],
        "backdrop": {"blur": 24}});
    scene
        .apply("wm", &[create("glass", "rect", &glass)])
        .unwrap();
    let load = scene.load_by_owner("out")["wm"];
    assert_eq!(load, 26, "a backdrop costs as much as an effect");
    assert!(scene.drop_effects("wm"));
    let node = scene.node("glass").unwrap();
    assert!(backdrop_of(&scene, "glass").is_null());
    assert_eq!(
        node.props.color,
        Some([1.0, 1.0, 1.0, 0.6]),
        "the tint stays"
    );
    assert!(!scene.drop_effects("wm"));
}

#[test]
fn a_backdrop_takes_its_bounds_and_nothing_beyond() {
    let mut scene = Scene::default();
    for (blur, saturation, valid) in [
        (2.0, 0.0, true),
        (128.0, 4.0, true),
        (1.99, 1.0, false),
        (128.01, 1.0, false),
        (8.0, -0.01, false),
        (8.0, 4.01, false),
    ] {
        let props = serde_json::json!({"size": [10, 10],
            "backdrop": {"blur": blur, "saturation": saturation}});
        let created = scene.apply("wm", &[create("edge", "rect", &props)]);
        assert_eq!(
            created.is_ok(),
            valid,
            "blur {blur}, saturation {saturation}"
        );
        if valid {
            assert_eq!(
                backdrop_of(&scene, "edge"),
                serde_json::json!({"blur": blur, "saturation": saturation})
            );
            let remove: Command =
                serde_json::from_value(serde_json::json!({"remove": {"id": "edge"}})).unwrap();
            scene.apply("wm", &[remove]).unwrap();
        }
    }
}

#[test]
fn the_watchdog_charges_a_backdrop_by_its_area() {
    let mut scene = Scene::default();
    let small = serde_json::json!({"size": [100, 40], "backdrop": {"blur": 24}});
    let large = serde_json::json!({"size": [1280, 800], "backdrop": {"blur": 24}});
    scene
        .apply("wm", &[create("small", "rect", &small)])
        .unwrap();
    scene
        .apply("panel", &[create("large", "rect", &large)])
        .unwrap();
    let load = scene.load_by_owner("out");
    assert_eq!(
        load["wm"],
        1 + 25,
        "up to 256x256 costs as much as an effect"
    );
    assert_eq!(load["panel"], 1 + 25 * 16, "each started 256x256 costs 25");
}

fn ordered(id: &str, order: crate::Order) -> Command {
    Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            order: Some(order),
            size: Some([10.0, 10.0]),
            ..PropsUpdate::default()
        },
    }
}

fn root_children(scene: &Scene) -> Vec<String> {
    scene.node(ROOT).unwrap().children.clone()
}

fn drawn_roots(scene: &Scene) -> Vec<String> {
    let roots = root_children(scene);
    scene
        .draw_list()
        .iter()
        .map(|p| p.node.id.clone())
        .filter(|id| roots.contains(id))
        .collect()
}

#[test]
fn the_orders_go_background_normal_held_overlay_lock() {
    use crate::Order::{Background, Held, Lock, Normal, Overlay};
    assert_eq!(crate::Order::ALL, [Background, Normal, Held, Overlay, Lock]);
    assert!(crate::Order::ALL.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(crate::Order::default(), Normal);
}

#[test]
fn the_core_draws_the_roots_by_order_whatever_the_order_of_creation() {
    use crate::Order::{Background, Held, Normal, Overlay};
    let mut scene = Scene::default();
    scene.apply("bar", &[ordered("bar", Overlay)]).unwrap();
    scene.apply("xp", &[ordered("xp", Normal)]).unwrap();
    scene.apply("drag", &[ordered("drag", Held)]).unwrap();
    scene.apply("mc", &[ordered("mc", Background)]).unwrap();
    scene.apply("tiling", &[group("tiling", ROOT)]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "xp", "tiling", "drag", "bar"]);
    assert_eq!(root_children(&scene), drawn_roots(&scene));
}

#[test]
fn inside_an_order_the_client_orders_with_move() {
    use crate::Order::{Background, Overlay};
    let mut scene = Scene::default();
    scene.apply("mc", &[ordered("mc", Background)]).unwrap();
    scene.apply("xp", &[group("xp", ROOT)]).unwrap();
    scene.apply("tiling", &[group("tiling", ROOT)]).unwrap();
    scene.apply("bar", &[ordered("bar", Overlay)]).unwrap();
    let to = |id: &str, index| Command::Move {
        id: id.into(),
        parent: None,
        index,
    };
    scene.apply("tiling", &[to("tiling", Some(0))]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "tiling", "xp", "bar"]);
    scene.apply("tiling", &[to("tiling", None)]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "xp", "tiling", "bar"]);
    scene.apply("bar", &[to("bar", Some(0))]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "xp", "tiling", "bar"]);
    scene.apply("mc", &[to("mc", None)]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "xp", "tiling", "bar"]);
}

#[test]
fn a_new_order_puts_the_group_on_top_of_its_new_order() {
    use crate::Order::{Background, Held};
    let mut scene = Scene::default();
    scene.apply("mc", &[ordered("mc", Background)]).unwrap();
    scene
        .apply("xp", &[group("xp", ROOT), group("xp-held", ROOT)])
        .unwrap();
    scene.apply("tiling", &[group("tiling", ROOT)]).unwrap();
    let hold = |order| Command::Update {
        id: "xp-held".into(),
        props: PropsUpdate {
            order: Some(order),
            ..PropsUpdate::default()
        },
    };
    scene.apply("xp", &[hold(Held)]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "xp", "tiling", "xp-held"]);
    scene.apply("xp", &[hold(Background)]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "xp-held", "xp", "tiling"]);
}

#[test]
fn a_surface_under_the_root_stays_in_the_normal_order() {
    use crate::Order::{Background, Overlay};
    let mut scene = scene_with_surface();
    scene.apply("mc", &[ordered("mc", Background)]).unwrap();
    scene.apply("bar", &[ordered("bar", Overlay)]).unwrap();
    scene.apply("wm", &[attach("s1", ROOT)]).unwrap();
    assert_eq!(drawn_roots(&scene), ["mc", "s1", "bar"]);
}

#[test]
fn no_client_takes_the_lock_order() {
    let mut scene = Scene::default();
    let err = scene
        .apply("evil", &[ordered("evil", crate::Order::Lock)])
        .unwrap_err();
    assert!(matches!(err.error, SceneError::Invalid(_)), "{err:?}");
    scene.apply("evil", &[group("evil", ROOT)]).unwrap();
    let err = scene
        .apply(
            "evil",
            &[Command::Update {
                id: "evil".into(),
                props: PropsUpdate {
                    order: Some(crate::Order::Lock),
                    ..PropsUpdate::default()
                },
            }],
        )
        .unwrap_err();
    assert!(matches!(err.error, SceneError::Invalid(_)), "{err:?}");
}

#[test]
fn only_a_group_has_an_order() {
    let mut scene = Scene::default();
    let err = scene
        .apply(
            "x",
            &[Command::Create {
                id: "r".into(),
                kind: NodeKind::Rect,
                parent: ROOT.into(),
                props: PropsUpdate {
                    order: Some(crate::Order::Overlay),
                    ..PropsUpdate::default()
                },
            }],
        )
        .unwrap_err();
    assert!(matches!(err.error, SceneError::WrongKind(..)), "{err:?}");
}

#[test]
fn the_order_survives_a_round_trip_and_normal_is_left_out() {
    let mut scene = Scene::default();
    scene
        .apply("mc", &[ordered("mc", crate::Order::Background)])
        .unwrap();
    let json = serde_json::to_value(&scene.node("mc").unwrap().props).unwrap();
    assert_eq!(json["order"], "background");
    let normal = serde_json::to_value(crate::Props::default()).unwrap();
    assert!(normal.get("order").is_none());
}

/// `count` rects under `parent`, ids `{prefix}{i}`.
fn rects(prefix: &str, parent: &str, count: usize) -> Vec<Command> {
    (0..count)
        .map(|i| Command::Create {
            id: format!("{prefix}{i}"),
            kind: NodeKind::Rect,
            parent: parent.into(),
            props: PropsUpdate::default(),
        })
        .collect()
}

/// The time of `Scene::check` plus `Scene::apply` of `commands`, the two
/// runs of one transaction in the core.
fn transaction_time(scene: &mut Scene, commands: &[Command]) -> std::time::Duration {
    let start = std::time::Instant::now();
    scene.check("wm", commands).unwrap();
    scene.apply("wm", commands).unwrap();
    start.elapsed()
}

/// sl-3: the place of a root child is a binary search over the sorted
/// root children, not a walk over all of them (was 57 s for 10000).
/// Four times the creates take 4 to 6 times as long, not 16 (bound 10);
/// the floor of 50 ms keeps a fast small run from making the ratio noise.
#[test]
fn ten_thousand_creates_under_the_root_take_linear_time() {
    let small = transaction_time(&mut Scene::default(), &rects("r", ROOT, 2500));
    let mut scene = Scene::default();
    let big = transaction_time(&mut scene, &rects("r", ROOT, 10_000));
    assert_eq!(scene.node(ROOT).unwrap().children.len(), 10_000);
    assert!(big < std::time::Duration::from_secs(2), "{big:?}");
    let floor = small.max(std::time::Duration::from_millis(50));
    assert!(big < 10 * floor, "2500 in {small:?}, 10000 in {big:?}");
}

/// A run of removes cleans the children of its parents once at its end: a
/// surface detaches once, although its group goes in the same run, the
/// place of a node after the run counts only the siblings that are left,
/// and a node goes once.
#[test]
fn a_run_of_removes_leaves_the_children_that_are_left_in_order() {
    let remove = |id: &str| Command::Remove {
        id: id.into(),
        to: None,
    };
    let mut scene = scene_with_surface();
    let mut setup = vec![group("g", ROOT), group("in", "g"), attach("s1", "in")];
    setup.extend(rects("c", "g", 4));
    scene.apply("wm", &setup).unwrap();
    let last = Command::Move {
        id: "c3".into(),
        parent: None,
        index: Some(1),
    };
    let run = [remove("s1"), remove("in"), remove("c1"), last];
    let effects = scene.apply("wm", &run).unwrap();
    assert_eq!(effects, vec![Effect::Detached("s1".into())]);
    assert_eq!(scene.node("g").unwrap().children, ["c0", "c3", "c2"]);
    assert!(scene.apply("wm", &[remove("c0"), remove("c0")]).is_err());
    assert_eq!(scene.node("g").unwrap().children, ["c0", "c3", "c2"]);
}

/// sl-3: a remove finds its place among the siblings and stops there
/// (was 3.4 s for 10000 in the core).
#[test]
fn ten_thousand_removes_of_siblings_take_linear_time() {
    let mut scene = Scene::default();
    let mut setup = vec![group("g", ROOT)];
    setup.extend(rects("c", "g", 10_000));
    scene.apply("wm", &setup).unwrap();
    let removes: Vec<Command> = (0..10_000)
        .map(|i| Command::Remove {
            id: format!("c{i}"),
            to: None,
        })
        .collect();
    let time = transaction_time(&mut scene, &removes);
    assert_eq!(scene.node("g").unwrap().children.len(), 0);
    assert!(time < std::time::Duration::from_secs(1), "{time:?}");
}
