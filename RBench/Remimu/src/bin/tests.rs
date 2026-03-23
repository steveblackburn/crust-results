use Remimu::*;

fn main() {
    let regexes = vec![
        "(b|a|as|q|)*?X",
        "((a)|(b))+",
        "asdf\\b",
        "^a(bc+|b[eh])g|.h$",
    ];
    let texts = vec![
        "asqbX",
        "aaaaaaaaaa",
        "asdf ",
        "abcg",
    ];

    for r in &regexes {
        for t in &texts {
            let mut tokens = Vec::new();
            let parsed = regex_parse(r, &mut tokens, 0);
            if parsed > 0 {
                let mut cap_pos = [-1i64; 16];
                let mut cap_span = [-1i64; 16];
                let match_len = regex_match(&tokens, t, 0, 16, &mut cap_pos, &mut cap_span);
                println!("Regex: {} | Text: {} -> Match Length: {}", r, t, match_len);
            } else {
                println!("Failed to parse regex: {}", r);
            }
        }
    }
}
