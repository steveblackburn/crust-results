use Phills_DHT::*;

fn uninitialise_test() -> bool {
    dht_init();
    let b = dht_is_initialised();
    !b
}

fn initialised_test() -> bool {
    dht_init();
    dht_init_table(0, 10, false);
    dht_is_initialised()
}

fn get_size_test_1() -> bool {
    dht_init();
    assert!(dht_init_table(0, 10, false));
    dht_get_size() == 10
}

fn get_size_test_2() -> bool {
    dht_init();
    assert!(dht_init_table(0, 254, false));
    dht_get_size() == 254
}

fn get_size_test_3() -> bool {
    dht_init();
    assert!(dht_init_table(1, 5, false));
    dht_get_size() == 4
}

fn get_size_test_4() -> bool {
    dht_init();
    assert!(dht_init_table(6, 11, false));
    dht_get_size() == 5
}

fn get_size_test_5() -> bool {
    dht_init();
    assert!(dht_init_table(1065, 1109, false));
    dht_get_size() == 44
}

fn check_bound_test_1() -> bool {
    dht_init();
    assert!(dht_init_table(1065, 1109, false));
    dht_get_lower_bound() == 1065
}

fn check_bound_test_2() -> bool {
    dht_init();
    assert!(dht_init_table(62, 1109, false));
    dht_get_lower_bound() == 62
}

fn check_bound_test_3() -> bool {
    dht_init();
    assert!(dht_init_table(0, 1109, false));
    dht_get_lower_bound() == 0
}

fn check_bound_test_4() -> bool {
    dht_init();
    assert!(dht_init_table(1065, 1109, false));
    dht_get_upper_bound() == 1109
}

fn check_bound_test_5() -> bool {
    dht_init();
    assert!(dht_init_table(0, 2, false));
    dht_get_upper_bound() == 2
}

fn read_write_1() -> bool {
    dht_init();
    assert!(dht_init_table(0, 20, false));
    dht_read(14) == 0
}

fn read_write_10() -> bool {
    let i: usize = 65;
    dht_init();
    assert!(dht_init_table(0, 20, false));
    
    dht_write(19, i);
    let j = dht_read(19);
    j == i
}

fn write_remap_read_1() -> bool {
    let i: usize = 65;
    dht_init();
    assert!(dht_init_table(0, 20, false));
    
    dht_write(13, i);
    assert!(dht_init_table(9, 14, true));
    
    let j = dht_read(13);
    j == i
}

fn write_remap_read_2() -> bool {
    let i: usize = 101;
    dht_init();
    assert!(dht_init_table(1, 6, false));
    dht_write(5, i);
    assert!(dht_init_table(2, 14, true));
    let j = dht_read(5);
    j == i
}

fn write_remap_read_3() -> bool {
    let i: usize = 1;
    dht_init();
    assert!(dht_init_table(101, 1600, false));
    dht_write(171, i);
    assert!(dht_init_table(100, 172, true));
    let j = dht_read(171);
    j == i
}

fn write_remap_read_4() -> bool {
    let i: usize = 65;
    dht_init();
    assert!(dht_init_table(0, 20, false));
    dht_write(0, i);
    assert!(dht_init_table(0, 4, true));
    let j = dht_read(0);
    j == i
}

fn write_remap_read_5() -> bool {
    let i: usize = 65;
    dht_init();
    assert!(dht_init_table(0, 20, false));
    dht_write(0, i);
    assert!(dht_init_table(0, 4, false));
    let j = dht_read(0);
    j == 0 // should be null/zero layout setup multipliers !!!
}

fn main() {
    let tests: &[(&str, fn() -> bool)] = &[
        ("uninitialise_test", uninitialise_test),
        ("initialised_test", initialised_test),
        ("get_size_test_1", get_size_test_1),
        ("get_size_test_2", get_size_test_2),
        ("get_size_test_3", get_size_test_3),
        ("get_size_test_4", get_size_test_4),
        ("get_size_test_5", get_size_test_5),
        ("check_bound_test_1", check_bound_test_1),
        ("check_bound_test_2", check_bound_test_2),
        ("check_bound_test_3", check_bound_test_3),
        ("check_bound_test_4", check_bound_test_4),
        ("check_bound_test_5", check_bound_test_5),
        ("read_write_1", read_write_1),
        ("read_write_10", read_write_10),
        ("write_remap_read_1", write_remap_read_1),
        ("write_remap_read_2", write_remap_read_2),
        ("write_remap_read_3", write_remap_read_3),
        ("write_remap_read_4", write_remap_read_4),
        ("write_remap_read_5", write_remap_read_5),
    ];

    let mut passed = 0;
    let mut failed = 0;

    for (i, (name, f)) in tests.iter().enumerate() {
        let result = f();
        print!("Test {} of {}. ({})", i + 1, tests.len(), name);
        if result {
            println!(" PASSED");
            passed += 1;
        } else {
            println!(" FAILED!");
            failed += 1;
        }
    }

    println!("finished. {} passed. {} failed.", passed, failed);
    assert_eq!(failed, 0);
}
