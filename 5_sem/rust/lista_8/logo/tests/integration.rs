use std::collections::HashSet;
use std::fs;
use std::path::Path;

use approx::assert_relative_eq;
use logo::graphics::SvgConfig;

fn load_program(name: &str) -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/programs")
            .join(name),
    )
    .unwrap_or_else(|e| panic!("nie udało się wczytać {name}: {e}"))
}

#[test]
fn star_draws_five_segments_and_returns_to_origin() {
    let source = load_program("01_star.logo");
    let scene = logo::execute(&source).expect("wykonanie 01_star.logo powinno się powieść");

    assert_eq!(scene.commands.len(), 5);

    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().pos.y, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().heading_deg, 0.0, epsilon = 1e-9);

    let document = logo::graphics::to_document(&scene, &SvgConfig::default());
    let svg_text = document.to_string();

    let xml =
        roxmltree::Document::parse(&svg_text).expect("wygenerowany SVG musi być poprawnym XML");
    let lines: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("line"))
        .collect();
    assert_eq!(lines.len(), 5);

    let first = lines[0];
    assert_relative_eq!(
        first.attribute("x1").unwrap().parse::<f64>().unwrap(),
        0.0,
        epsilon = 1e-9
    );
    assert_relative_eq!(
        first.attribute("y1").unwrap().parse::<f64>().unwrap(),
        0.0,
        epsilon = 1e-9
    );
    assert_relative_eq!(
        first.attribute("x2").unwrap().parse::<f64>().unwrap(),
        0.0,
        epsilon = 1e-9
    );
    assert_relative_eq!(
        first.attribute("y2").unwrap().parse::<f64>().unwrap(),
        -100.0,
        epsilon = 1e-9
    );
}

#[test]
fn case_insensitive_commands_and_procedures() {
    let source = "TO STAR\n  REPEAT 5 [ FORWARD 100 RIGHT 144 ]\nEND\nCS\nsTaR\n";
    let scene = logo::execute(source).expect("komendy powinny być case-insensitive");
    assert_eq!(scene.commands.len(), 5);
    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().pos.y, 0.0, epsilon = 1e-9);
}

#[test]
fn squares_draws_144_colored_segments_deterministically() {
    let source = load_program("02_squares.logo");
    let allowed_colors: HashSet<&str> = ["red", "orange", "yellow", "green", "blue", "violet"]
        .into_iter()
        .collect();

    let scene1 = logo::execute_with_seed(&source, Some(42))
        .expect("wykonanie 02_squares.logo powinno się powieść");
    let scene2 = logo::execute_with_seed(&source, Some(42))
        .expect("powtórne wykonanie z tym samym ziarnem powinno się powieść");

    assert_eq!(scene1.commands.len(), 144);
    assert_eq!(scene1.commands, scene2.commands);
    assert_relative_eq!(scene1.active_turtle().pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene1.active_turtle().pos.y, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene1.active_turtle().heading_deg, 0.0, epsilon = 1e-9);

    let svg_text = logo::graphics::to_document(&scene1, &SvgConfig::default()).to_string();
    let xml =
        roxmltree::Document::parse(&svg_text).expect("wygenerowany SVG musi być poprawnym XML");
    let lines: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("line"))
        .collect();
    assert_eq!(lines.len(), 144);

    let used_colors: HashSet<&str> = lines
        .iter()
        .map(|line| line.attribute("stroke").expect("każdy odcinek ma stroke"))
        .collect();

    assert!(
        used_colors.len() > 1,
        "powinno zostać wylosowanych wiele kolorów"
    );
    assert!(
        used_colors.is_subset(&allowed_colors),
        "użyto nieoczekiwanych kolorów: {used_colors:?}"
    );
}

#[test]
fn logo_spiral_emits_144_rotated_labels_with_expanding_viewbox_and_turtle() {
    let source = load_program("03_logo_spiral.logo");
    let scene = logo::execute(&source).expect("wykonanie 03_logo_spiral.logo powinno się powieść");

    assert!(scene.window_mode);
    assert!(scene.active_turtle().visible);
    assert_eq!(scene.commands.len(), 144);
    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().pos.y, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().heading_deg, 0.0, epsilon = 1e-9);

    let svg_text = logo::graphics::to_document(&scene, &SvgConfig::default()).to_string();
    let xml =
        roxmltree::Document::parse(&svg_text).expect("wygenerowany SVG musi być poprawnym XML");

    let line_count = xml.descendants().filter(|n| n.has_tag_name("line")).count();
    assert_eq!(line_count, 0);

    let texts: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .collect();
    assert_eq!(texts.len(), 144);

    for (idx, text_node) in texts.iter().enumerate() {
        let expected_size = (idx + 1) as f64;
        let expected_heading = ((idx * 10) % 360) as f64;
        let expected_rot = expected_heading - 90.0;

        assert_eq!(text_node.text().map(str::trim), Some("Logo"));
        let font_size: f64 = text_node
            .attribute("font-size")
            .expect("font-size")
            .parse()
            .unwrap();
        assert_relative_eq!(font_size, expected_size, epsilon = 1e-9);

        let transform = text_node.attribute("transform").expect("transform");
        assert!(
            transform.contains(&format!("rotate({expected_rot})")),
            "oczekiwano rotate({expected_rot}) w '{transform}'"
        );
    }

    let svg_root = xml.root_element();
    let vb: Vec<f64> = svg_root
        .attribute("viewBox")
        .expect("viewBox")
        .split_whitespace()
        .map(|v| v.parse::<f64>().unwrap())
        .collect();
    assert_eq!(vb.len(), 4);
    assert!(vb[2] > 1000.0, "viewBox width powinno być > 1000: {vb:?}");
    assert!(vb[3] > 1000.0, "viewBox height powinno być > 1000: {vb:?}");

    let turtle_markers: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("polygon") && n.attribute("data-role") == Some("turtle"))
        .collect();
    assert_eq!(turtle_markers.len(), 1);
}

#[test]
fn hideturtle_omits_turtle_marker_and_nested_repeat_preserves_repcount() {
    let source = r#"
clearscreen hideturtle
repeat 2 [
  repeat 3 [
    setlabelheight repcount
    label "X
  ]
  setlabelheight repcount * 10
  label "Outer
]
"#;
    let scene = logo::execute(source).expect("zagnieżdżony repeat powinien działać");
    assert!(!scene.active_turtle().visible);

    let svg_text = logo::graphics::to_document(&scene, &SvgConfig::default()).to_string();
    let xml = roxmltree::Document::parse(&svg_text).unwrap();

    let turtle_markers = xml
        .descendants()
        .filter(|n| n.attribute("data-role") == Some("turtle"))
        .count();
    assert_eq!(turtle_markers, 0);

    let sizes: Vec<f64> = xml
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .map(|n| n.attribute("font-size").unwrap().parse().unwrap())
        .collect();
    assert_eq!(sizes, vec![1.0, 2.0, 3.0, 10.0, 1.0, 2.0, 3.0, 20.0]);
}

#[test]
fn tree_draws_fractal_recursively_and_returns_to_origin() {
    let source = load_program("04_tree.logo");
    let scene = logo::execute(&source).expect("wykonanie 04_tree.logo powinno się powieść");

    assert!(
        scene.commands.len() > 500,
        "oczekiwano > 500 odcinków drzewa, otrzymano {}",
        scene.commands.len()
    );

    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-6);
    assert_relative_eq!(scene.active_turtle().pos.y, 0.0, epsilon = 1e-6);
    assert_relative_eq!(scene.active_turtle().heading_deg, 0.0, epsilon = 1e-6);

    let svg_text = logo::graphics::to_document(&scene, &SvgConfig::default()).to_string();
    let xml =
        roxmltree::Document::parse(&svg_text).expect("wygenerowany SVG musi być poprawnym XML");
    let line_count = xml.descendants().filter(|n| n.has_tag_name("line")).count();
    assert_eq!(line_count, scene.commands.len());
}

#[test]
fn fern_draws_recursive_fronds_and_returns_to_start() {
    let source = load_program("05_fern.logo");
    let scene = logo::execute(&source).expect("wykonanie 05_fern.logo powinno się powieść");

    assert!(scene.window_mode);
    assert!(
        scene.commands.len() > 1000,
        "oczekiwano > 1000 odcinków paproci, otrzymano {}",
        scene.commands.len()
    );

    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-6);
    assert_relative_eq!(scene.active_turtle().pos.y, -150.0, epsilon = 1e-6);
    assert_relative_eq!(scene.active_turtle().heading_deg, 0.0, epsilon = 1e-6);

    let svg_text = logo::graphics::to_document(&scene, &SvgConfig::default()).to_string();
    let xml =
        roxmltree::Document::parse(&svg_text).expect("wygenerowany SVG musi być poprawnym XML");
    let line_count = xml.descendants().filter(|n| n.has_tag_name("line")).count();
    assert_eq!(line_count, scene.commands.len());
}

#[test]
fn unary_and_binary_minus_evaluate_correctly() {
    let source = r#"
to step :a :b
  fd :a
  fd :b
end
clearscreen
fd -10
fd 10 - 5
fd 10-5
fd 2 * -3
fd --4
step 20 -5
"#;
    let scene =
        logo::execute(source).expect("wyrażenia z unarnym i binarnym minusem powinny działać");
    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().pos.y, 13.0, epsilon = 1e-9);
}

#[test]
fn turtles_race_draws_two_parallel_vertical_tracks() {
    let source = load_program("06_turtles.logo");
    let scene = logo::execute_with_seed(&source, Some(7))
        .expect("wykonanie 06_turtles.logo powinno się powieść");

    assert_eq!(scene.turtles.len(), 2);
    assert_eq!(scene.active_turtle, 2);
    assert_eq!(scene.commands.len(), 200);

    let t1 = scene.turtle(1).expect("powinien istnieć żółw 1");
    let t2 = scene.turtle(2).expect("powinien istnieć żółw 2");

    assert_relative_eq!(t1.pos.x, 0.0, epsilon = 1e-9);
    assert!(t1.pos.y > 0.0, "żółw 1 powinien ruszyć się w górę");
    assert_relative_eq!(t1.heading_deg, 0.0, epsilon = 1e-9);

    assert_relative_eq!(t2.pos.x, 100.0, epsilon = 1e-9);
    assert!(t2.pos.y > 0.0, "żółw 2 powinien ruszyć się w górę");
    assert_relative_eq!(t2.heading_deg, 0.0, epsilon = 1e-9);

    let svg_text = logo::graphics::to_document(&scene, &SvgConfig::default()).to_string();
    let xml =
        roxmltree::Document::parse(&svg_text).expect("wygenerowany SVG musi być poprawnym XML");

    let lines: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("line"))
        .collect();
    assert_eq!(lines.len(), 200);

    let mut left_track = 0usize;
    let mut right_track = 0usize;
    for line in &lines {
        let x1: f64 = line.attribute("x1").unwrap().parse().unwrap();
        let x2: f64 = line.attribute("x2").unwrap().parse().unwrap();
        assert_relative_eq!(x1, x2, epsilon = 1e-9);
        if (x1 - 0.0).abs() < 1e-9 {
            left_track += 1;
        } else if (x1 - 100.0).abs() < 1e-9 {
            right_track += 1;
        } else {
            panic!("nieoczekiwana współrzędna x={x1} odcinka wyścigu żółwi");
        }
    }
    assert_eq!(left_track, 100);
    assert_eq!(right_track, 100);

    let turtle_markers: Vec<_> = xml
        .descendants()
        .filter(|n| n.has_tag_name("polygon") && n.attribute("data-role") == Some("turtle"))
        .collect();
    assert_eq!(turtle_markers.len(), 2);
}

#[test]
fn clearscreen_resets_all_turtles_and_setturtle_rejects_non_positive_id() {
    let source = "setturtle 2 fd 50 setturtle 3 rt 90 fd 40 clearscreen fd 10";
    let scene = logo::execute(source).expect("clearscreen powinien zresetować wszystkie żółwie");

    assert_eq!(scene.turtles.len(), 1);
    assert_eq!(scene.active_turtle, 1);
    assert_eq!(scene.commands.len(), 1);
    assert_relative_eq!(scene.active_turtle().pos.x, 0.0, epsilon = 1e-9);
    assert_relative_eq!(scene.active_turtle().pos.y, 10.0, epsilon = 1e-9);

    assert!(logo::execute("setturtle 0").is_err());
    assert!(logo::execute("setturtle -2").is_err());
}

#[test]
fn to_inside_list_is_not_parsed_as_proc_and_infinite_recursion_errors() {
    let scene = logo::execute("label [to be or not to be]")
        .expect("słowo 'to' wewnątrz listy nie powinno być traktowane jako definicja procedury");
    assert_eq!(scene.commands.len(), 1);

    let err = logo::execute("to loop loop end loop")
        .expect_err("nieskończona rekurencja powinna zwrócić błąd wykonania");
    assert!(
        err.to_string().contains("głębokość rekurencji"),
        "nieoczekiwany komunikat błędu: {err}"
    );
}
