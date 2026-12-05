//! A node's rules must follow later changes to it and to its neighbours, including
//! rules it could not match when it was first styled.

mod support;
use support::*;

use bevy::color::palettes::css;
use bevy::prelude::*;

use superui_css::html_type_name;
use superui_css::prelude::*;

const CSS: &str = r#"
li                   { background-color: white; }
.item:nth-child(2)   { background-color: red; }
.picked + .mate      { background-color: green; }
.open .leaf          { background-color: blue; }
.last:last-child     { background-color: purple; }
"#;

fn background(app: &mut App, node: Entity) -> [u8; 4] {
    let color = app
        .world()
        .get::<BackgroundColor>(node)
        .expect("styled node")
        .0;
    color.to_srgba().to_u8_array()
}

fn item(app: &mut App) -> Entity {
    app.world_mut()
        .spawn((Node::default(), html_type_name("li")))
        .id()
}

fn set_classes(app: &mut App, node: Entity, classes: &str) {
    app.world_mut()
        .entity_mut(node)
        .insert(ClassList::new(classes));
    app.update();
    app.update();
}

#[test]
fn rules_gained_after_the_first_styling_follow_later_changes() {
    put_css("restyle.css", CSS);
    let mut app = test_app();
    let handle = app
        .world()
        .resource::<AssetServer>()
        .clone()
        .load_style_sheet("restyle.css");
    let root = app
        .world_mut()
        .spawn((
            Node::default(),
            html_type_name("ul"),
            Styled::new(handle.clone()),
        ))
        .id();
    let first = item(&mut app);
    let second = item(&mut app);
    app.world_mut()
        .entity_mut(root)
        .add_children(&[first, second]);
    load_until_ready(&mut app, &handle);
    app.update();
    let white = css::WHITE.to_u8_array();
    assert_eq!(background(&mut app, second), white);

    // A positional rule gained with a class, then broken by a new earlier sibling.
    set_classes(&mut app, second, "item");
    assert_eq!(background(&mut app, second), css::RED.to_u8_array());
    let inserted = item(&mut app);
    app.world_mut()
        .entity_mut(root)
        .insert_children(0, &[inserted]);
    app.update();
    app.update();
    assert_eq!(background(&mut app, second), white);

    // A sibling rule, driven by the neighbour changing.
    set_classes(&mut app, second, "mate");
    set_classes(&mut app, first, "picked");
    assert_eq!(background(&mut app, second), css::GREEN.to_u8_array());
    set_classes(&mut app, first, "");
    assert_eq!(background(&mut app, second), white);

    // An ancestor rule, driven by the ancestor changing.
    set_classes(&mut app, second, "leaf");
    set_classes(&mut app, root, "open");
    assert_eq!(background(&mut app, second), css::BLUE.to_u8_array());
    set_classes(&mut app, root, "");
    assert_eq!(background(&mut app, second), white);

    // A last-child rule, broken by an appended sibling.
    set_classes(&mut app, second, "last");
    assert_eq!(background(&mut app, second), css::PURPLE.to_u8_array());
    let appended = item(&mut app);
    app.world_mut().entity_mut(root).add_children(&[appended]);
    app.update();
    app.update();
    assert_eq!(background(&mut app, second), white);
}

/// Equal specificity: the later rule wins, whether or not either names a class.
const ORDER_CSS: &str = r#"
.early       { background-color: red; }
:first-child { background-color: green; }
.late        { background-color: blue; }
"#;

#[test]
fn source_order_decides_between_rules_with_and_without_a_class() {
    put_css("order.css", ORDER_CSS);
    let mut app = test_app();
    let handle = app
        .world()
        .resource::<AssetServer>()
        .clone()
        .load_style_sheet("order.css");
    let root = app
        .world_mut()
        .spawn((
            Node::default(),
            html_type_name("ul"),
            Styled::new(handle.clone()),
        ))
        .id();
    let only = item(&mut app);
    app.world_mut().entity_mut(root).add_children(&[only]);
    load_until_ready(&mut app, &handle);

    set_classes(&mut app, only, "early");
    assert_eq!(background(&mut app, only), css::GREEN.to_u8_array());
    set_classes(&mut app, only, "late");
    assert_eq!(background(&mut app, only), css::BLUE.to_u8_array());
}
