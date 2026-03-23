use SimpleXML::parser::parse_xml;

fn test_xml() {
    let s = "<programmer>\
    <name>Kien Nguyen Trung</name>\
    <languages>\
    <language>C</language>\
    <language>C++</language>\
    <language>Python</language>\
    <language>Ruby</language>\
    <language>Objective C</language>\
    <language>Java</language>\
    <language>Javascript</language>\
    <language>Lua</language>\
    <language>C#</language>\
    <language>PHP</language>\
    </languages> \
    </programmer>";

    let elem = parse_xml(s).expect("Failed to parse XML");
    assert_eq!(elem.tag_name, "programmer");
    assert_eq!(elem.children.len(), 2);

    let child1 = &elem.children[0];
    assert_eq!(child1.tag_name, "name");
    assert_eq!(child1.children.len(), 0);
    assert_eq!(child1.value, "Kien Nguyen Trung");

    let child2 = &elem.children[1];
    assert_eq!(child2.tag_name, "languages");
    assert_eq!(child2.children.len(), 10);

    let list_languages = [
        "C", "C++", "Python", "Ruby", "Objective C", "Java", "Javascript", "Lua", "C#", "PHP"
    ];

    for i in 0..10 {
        let child = &child2.children[i];
        assert_eq!(child.value, list_languages[i]);
        assert_eq!(child.tag_name, "language");
    }

    println!("PASSED Test parser xml");
}

fn main() {
    test_xml();
}