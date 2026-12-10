use std::collections::HashSet;
use std::fs;
use std::path::Path;

use approx::assert_relative_eq;
use logo::graphics::{Scene, SvgConfig, Turtle};
use roxmltree::{Document, Node};

fn run_program(name: &str, seed: Option<u64>) -> (Scene, String) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/programs")
        .join(name);
    let source = fs::read_to_string(path).unwrap();
    let scene = logo::execute_with_seed(&source, seed).unwrap();
    let svg = logo::graphics::to_document(&scene, &SvgConfig::default()).to_string();
    (scene, svg)
}

fn tags<'a>(xml: &'a Document<'a>, tag: &str) -> Vec<Node<'a, 'a>> {
    xml.descendants().filter(|n| n.has_tag_name(tag)).collect()
}

fn attr_f64(node: Node<'_, '_>, name: &str) -> f64 {
    node.attribute(name).unwrap().parse().unwrap()
}

fn assert_pose(turtle: &Turtle, x: f64, y: f64, heading: f64, eps: f64) {
    assert_relative_eq!(turtle.pos.x, x, epsilon = eps);
    assert_relative_eq!(turtle.pos.y, y, epsilon = eps);
    assert_relative_eq!(turtle.heading_deg, heading, epsilon = eps);
}

#[test]
fn program_01_star() {
    let (scene, svg) = run_program("01_star.logo", None);
    let xml = Document::parse(&svg).unwrap();
    assert_eq!(tags(&xml, "line").len(), 5);
    assert_pose(scene.active_turtle(), 0.0, 0.0, 0.0, 1e-9);
}

#[test]
fn program_02_squares() {
    let (scene1, svg) = run_program("02_squares.logo", Some(42));
    let (scene2, _) = run_program("02_squares.logo", Some(42));
    assert_eq!(scene1.commands, scene2.commands);
    assert_pose(scene1.active_turtle(), 0.0, 0.0, 0.0, 1e-9);

    let xml = Document::parse(&svg).unwrap();
    let lines = tags(&xml, "line");
    assert_eq!(lines.len(), 144);
    let colors: HashSet<_> = lines
        .iter()
        .map(|l| l.attribute("stroke").unwrap())
        .collect();
    assert!(colors.len() > 1);
}

#[test]
fn program_03_logo_spiral() {
    let (scene, svg) = run_program("03_logo_spiral.logo", None);
    assert!(scene.window_mode && scene.active_turtle().visible);
    assert_pose(scene.active_turtle(), 0.0, 0.0, 0.0, 1e-9);

    let xml = Document::parse(&svg).unwrap();
    let texts = tags(&xml, "text");
    assert_eq!(tags(&xml, "line").len(), 0);
    assert_eq!(texts.len(), 144);
    assert_eq!(texts[0].text().map(str::trim), Some("Logo"));
    assert_relative_eq!(attr_f64(texts[0], "font-size"), 1.0, epsilon = 1e-9);
    assert_relative_eq!(attr_f64(texts[143], "font-size"), 144.0, epsilon = 1e-9);
    assert!(
        texts[1]
            .attribute("transform")
            .unwrap()
            .contains("rotate(-80)")
    );
}

#[test]
fn program_04_tree() {
    let (scene, svg) = run_program("04_tree.logo", None);
    let xml = Document::parse(&svg).unwrap();
    assert!(tags(&xml, "line").len() > 500);
    assert_pose(scene.active_turtle(), 0.0, 0.0, 0.0, 1e-6);
}

#[test]
fn program_05_fern() {
    let (scene, svg) = run_program("05_fern.logo", None);
    let xml = Document::parse(&svg).unwrap();
    assert!(scene.window_mode && tags(&xml, "line").len() > 1000);
    assert_pose(scene.active_turtle(), 0.0, -150.0, 0.0, 1e-6);
}

#[test]
fn program_06_turtles() {
    let (scene, svg) = run_program("06_turtles.logo", Some(7));
    let (t1, t2) = (scene.turtle(1).unwrap(), scene.turtle(2).unwrap());
    assert_relative_eq!(t1.pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(t2.pos.x, 100.0, epsilon = 1e-9);
    assert!(t1.pos.y > 0.0 && t2.pos.y > 0.0);

    let xml = Document::parse(&svg).unwrap();
    let lines = tags(&xml, "line");
    assert_eq!(lines.len(), 200);
    assert!(lines.iter().all(|l| {
        let (x1, x2) = (attr_f64(*l, "x1"), attr_f64(*l, "x2"));
        (x1 - x2).abs() < 1e-9 && (x1.abs() < 1e-9 || (x1 - 100.0).abs() < 1e-9)
    }));
}

#[test]
fn program_07_choices() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/07_choices.logo");
    let source = fs::read_to_string(path).unwrap();
    let result = logo::execute_full(&source).unwrap();

    let expected: Vec<String> = ["small", "medium", "large"]
        .into_iter()
        .flat_map(|size| {
            [
                "vanilla",
                "ultra chocolate",
                "lychee",
                "rum raisin",
                "ginger",
            ]
            .into_iter()
            .flat_map(move |flavor| {
                ["cone", "cup"]
                    .into_iter()
                    .map(move |cup| format!("{size} {flavor} {cup}"))
            })
        })
        .collect();

    assert_eq!(result.output, expected);
}

#[test]
fn edge_cases() {
    let s = logo::execute("TO S REPEAT 5 [ FORWARD 100 RIGHT 144 ] END CLEARSCREEN s").unwrap();
    assert_pose(s.active_turtle(), 0.0, 0.0, 0.0, 1e-9);

    let s = logo::execute(
        "to step :a :b fd :a fd :b end\nfd -10 fd 10 - 5 fd 10-5 fd 2 * -3 fd --4 step 20 -5",
    )
    .unwrap();
    assert_pose(s.active_turtle(), 0.0, 13.0, 0.0, 1e-9);

    let s = logo::execute("setturtle 2 fd 50 clearscreen fd 10").unwrap();
    assert_eq!((s.turtles.len(), s.commands.len()), (1, 1));
    assert_pose(s.active_turtle(), 0.0, 10.0, 0.0, 1e-9);

    assert_eq!(
        logo::execute("label [to be or not to be]")
            .unwrap()
            .commands
            .len(),
        1
    );
    assert!(logo::execute("setturtle 0").is_err());
    assert!(logo::execute("to loop loop end loop").is_err());
}
