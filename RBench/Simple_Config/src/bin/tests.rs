use Simple_Config::parser::cfg_parse;
use Simple_Config::{Cfg, CfgColor, CfgVal};

fn main() {
    let src = "# A sample config file for a generic text editor\n\
               font: \"JetBrainsMono Nerd Font\"\n\
               font.size: 14\n\
               zoom: 1.5\n\
               line_numbers: true\n\
               bg.color: rgba(255, 255, 255, 1)\n";

    let mut cfg = Cfg::new();
    cfg_parse(src, &mut cfg).expect("Failed to parse config");

    let font = cfg.get_string("font", "Noto Sans Mono");
    let font_size = cfg.get_int("font.size", 12);
    let zoom = cfg.get_float("zoom", 1.0);
    let line_num = cfg.get_bool("line_numbers", false);
    
    let default_color = CfgColor { r: 0, g: 0, b: 0, a: 0 };
    let bg = cfg.get_color("bg.color", default_color);

    assert_eq!(font, "JetBrainsMono Nerd Font");
    assert_eq!(font_size, 14);
    assert_eq!(zoom, 1.5);
    assert_eq!(line_num, true);
    assert_eq!(bg.r, 255);
    assert_eq!(bg.g, 255);
    assert_eq!(bg.b, 255);

    println!("PASSED Test parser config");
}
