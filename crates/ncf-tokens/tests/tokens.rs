use ncf_tokens::{contrast, generate, root, Rgba, Tokens, CSS_PATH, RUST_PATH, TOKENS_PATH};

const CASTS: [&str; 2] = ["dark", "light"];

const GROUNDS: [&str; 13] =
    ["void", "deep", "panel", "panel_2", "sunken", "side_bg", "titlebar", "toolbar_bg", "stage", "field", "lane_bg", "menu_bg", "seg_on"];

const WHITE: Rgba = Rgba(255, 255, 255, 255);

fn load() -> Tokens {
    Tokens::load(&std::fs::read_to_string(root().join(TOKENS_PATH)).unwrap()).unwrap()
}

fn over(top: Rgba, bottom: Rgba) -> Rgba {
    let a = top.3 as f64 / 255.0;
    let m = |t: u8, b: u8| (t as f64 * a + b as f64 * (1.0 - a)).round() as u8;
    Rgba(m(top.0, bottom.0), m(top.1, bottom.1), m(top.2, bottom.2), 255)
}

fn need(cast: &str, what: &str, fg: Rgba, bg: Rgba, min: f64) {
    let r = contrast(fg, bg);
    assert!(r >= min, "{cast}: {what} is {r:.2}:1, under {min}:1");
}

#[test]
fn the_generated_files_match_the_tokens() {
    let (r, c) = generate().unwrap();
    assert_eq!(std::fs::read_to_string(root().join(RUST_PATH)).unwrap(), r, "run `cargo run -p ncf-tokens`");
    assert_eq!(std::fs::read_to_string(root().join(CSS_PATH)).unwrap(), c, "run `cargo run -p ncf-tokens`");
}

#[test]
fn every_text_colour_reads_on_every_ground() {
    let t = load();
    for cast in CASTS {
        let c = |n: &str| t.color(cast, n).unwrap();
        for bg in GROUNDS {
            for fg in ["text", "text_2", "text_3", "signal_hi"] {
                need(cast, &format!("{fg} on {bg}"), c(fg), over(c(bg), c("void")), 4.5);
            }
        }
        for under in ["side_bg", "deep", "menu_bg"] {
            for fill in ["nav_on", "hover", "signal_soft"] {
                let ground = over(c(fill), over(c(under), c("void")));
                need(cast, &format!("nav_on_text on {fill} over {under}"), c("nav_on_text"), ground, 4.5);
                need(cast, &format!("text_2 on {fill} over {under}"), c("text_2"), ground, 4.5);
            }
        }
        need(cast, "paper_text on paper", c("paper_text"), c("paper"), 4.5);
        need(cast, "paper_text_2 on paper", c("paper_text_2"), c("paper"), 4.5);
    }
}

#[test]
fn text_on_fills_reads_in_both_casts() {
    let t = load();
    for cast in CASTS {
        let c = |n: &str| t.color(cast, n).unwrap();
        for fill in ["signal", "signal_deep"] {
            need(cast, &format!("ink on {fill}"), c("ink"), c(fill), 4.5);
        }
        need(cast, "on_danger on danger", c("on_danger"), c("danger"), 4.5);
        need(cast, "toast_text on toast_bg", c("toast_text"), c("toast_bg"), 4.5);
        need(cast, "tooltip_text on tooltip", c("tooltip_text"), c("tooltip"), 4.5);
        need(cast, "the ok icon on a notice", c("toast_ok"), c("toast_bg"), 3.0);
        for (i, b) in t.brights(cast).unwrap().into_iter().enumerate() {
            need(cast, &format!("on_tile on bright {i}"), c("on_tile"), b, 4.5);
        }
        for (i, a) in t.list(cast, "avatars").unwrap().into_iter().enumerate() {
            need(cast, &format!("white initials on avatar {i}"), WHITE, a, 4.5);
        }
    }
}

#[test]
fn text_on_soft_washes_reads_in_both_casts() {
    let t = load();
    for cast in CASTS {
        let c = |n: &str| t.color(cast, n).unwrap();
        let mut pairs = vec![
            ("ok_text", c("ok_text"), c("ok_soft")),
            ("info_text", c("info_text"), c("info_soft")),
            ("danger_hi", c("danger_hi"), c("danger_soft")),
            ("signal_hi", c("signal_hi"), c("signal_soft")),
        ];
        let soft = t.list(cast, "tag_soft").unwrap();
        for (i, fg) in t.list(cast, "tag_text").unwrap().into_iter().enumerate() {
            pairs.push(("tag text", fg, soft[i]));
        }
        for under in ["deep", "panel_2", "menu_bg"] {
            let base = over(c(under), c("void"));
            for (name, fg, wash) in &pairs {
                need(cast, &format!("{name} on its wash over {under}"), *fg, over(*wash, base), 4.5);
            }
        }
    }
}

#[test]
fn controls_and_marks_stand_out_from_their_ground() {
    let t = load();
    for cast in CASTS {
        let c = |n: &str| t.color(cast, n).unwrap();
        for bg in GROUNDS {
            need(cast, &format!("focus ring on {bg}"), c("focus"), over(c(bg), c("void")), 3.0);
        }
        for edge in ["control_line", "switch_off"] {
            for bg in ["field", "deep", "void", "side_bg", "menu_bg"] {
                need(cast, &format!("{edge} on {bg}"), c(edge), over(c(bg), c("void")), 3.0);
            }
        }
        for (i, g) in t.groups(cast).unwrap().into_iter().enumerate() {
            for bg in ["lane_bg", "deep"] {
                need(cast, &format!("group {i} on {bg}"), g, c(bg), 3.0);
            }
        }
    }
}

#[test]
fn the_accent_is_ink_and_reads_as_text() {
    let t = load();
    for cast in CASTS {
        let c = |n: &str| t.color(cast, n).unwrap();
        assert_eq!(c("signal"), c("text"), "{cast}: the primary fill is the text colour, so controls stay monochrome");
        assert_eq!(c("signal_hi"), c("text"), "{cast}: accent text is plain text");
        need(cast, "signal on void", c("signal"), c("void"), 4.5);
    }
}

#[test]
fn the_ground_is_flat_and_the_mesh_is_the_only_colour() {
    let t = load();
    for cast in CASTS {
        let c = |n: &str| t.color(cast, n).unwrap();
        for w in ["wall_a", "wall_b", "wall_c", "glow"] {
            assert_eq!(c(w).3, 0, "{cast}: {w} is a clear wash, the window ground is flat");
        }
        assert_eq!(c("wall_from"), c("void"), "{cast}: the wallpaper starts at the ground");
        assert_eq!(c("wall_to"), c("void"), "{cast}: the wallpaper ends at the ground");
        let base = t.list(cast, "mesh").unwrap()[0];
        need(cast, "hero text on the mesh base", Rgba(0xfa, 0xfa, 0xfa, 255), base, 4.5);
    }
    assert_eq!(t.list("dark", "avatars").unwrap(), t.list("light", "avatars").unwrap(), "avatars are the same in both casts");
}

#[test]
fn every_shadow_has_one_or_two_layers_in_both_casts() {
    let t = load();
    for cast in CASTS {
        for k in ncf_tokens::SHADOWS {
            let l = t.shadow(cast, k).unwrap();
            assert!(!l.is_empty() && l.len() <= ncf_tokens::SHADOW_LAYERS, "{cast}: shadow {k}");
        }
    }
}

#[test]
fn covers_and_the_mark_are_the_same_in_both_casts_and_carry_white_initials() {
    let t = load();
    for list in ["cover_base", "cover_a", "cover_b", "mark"] {
        assert_eq!(t.list("dark", list).unwrap(), t.list("light", list).unwrap(), "{list} is the same in both casts");
    }
    for (i, base) in t.list("light", "cover_base").unwrap().into_iter().enumerate() {
        need("both", &format!("white 700 initials on cover {i}"), WHITE, base, 3.0);
    }
}
