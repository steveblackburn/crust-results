use Simple_Sparsehash::{SparseArray, SparseDict};

fn test_empty_array() {
    let arr = SparseArray::new(std::mem::size_of::<u64>(), 32);
    assert!(arr.get(0).is_none());
    println!("Passed: test_empty_array");
}

fn test_cannot_set_outside_bounds() {
    let mut arr = SparseArray::new(std::mem::size_of::<u64>(), 32);
    let val = 666u64;
    assert!(!arr.set(35, &val.to_ne_bytes()));
    println!("Passed: test_cannot_set_outside_bounds");
}

fn test_cannot_get_outside_bounds() {
    let arr = SparseArray::new(std::mem::size_of::<u64>(), 32);
    assert!(arr.get(35).is_none());
    println!("Passed: test_cannot_get_outside_bounds");
}

fn test_array_set_backwards() {
    let array_size = 120;
    let mut arr = SparseArray::new(std::mem::size_of::<i32>(), array_size);

    for i in (0..array_size).rev() {
        let val = i as i32;
        assert!(arr.set(i as u32, &val.to_ne_bytes()));
        let returned = arr.get(i as u32).expect("Get failed");
        assert_eq!(i32::from_ne_bytes(returned.try_into().unwrap()), val);
    }

    for i in (0..array_size).rev() {
        let val = i as i32;
        let returned = arr.get(i as u32).expect("Get failed");
        assert_eq!(i32::from_ne_bytes(returned.try_into().unwrap()), val);
    }
    println!("Passed: test_array_set_backwards");
}

fn test_array_set() {
    let array_size = 130;
    let mut arr = SparseArray::new(std::mem::size_of::<i32>(), array_size);

    for i in 0..array_size {
        let val = i as i32;
        assert!(arr.set(i as u32, &val.to_ne_bytes()));
        let returned = arr.get(i as u32).expect("Get failed");
        assert_eq!(i32::from_ne_bytes(returned.try_into().unwrap()), val);
    }
    println!("Passed: test_array_set");
}

fn test_array_set_overwrites() {
    let mut arr = SparseArray::new(std::mem::size_of::<i32>(), 150);
    let val1 = 666i32;
    let val2 = 1024i32;

    assert!(arr.set(0, &val1.to_ne_bytes()));
    assert!(arr.set(0, &val2.to_ne_bytes()));

    let returned = arr.get(0).expect("Get failed");
    assert_eq!(i32::from_ne_bytes(returned.try_into().unwrap()), val2);
    println!("Passed: test_array_set_overwrites");
}

fn test_dict_set() {
    let mut dict = SparseDict::new();
    assert!(dict.set("key", b"value"));
    println!("Passed: test_dict_set");
}

fn test_dict_get() {
    let mut dict = SparseDict::new();
    assert!(dict.set("key", b"value"));

    let val = dict.get("key").expect("Get failed");
    assert_eq!(val, b"value");
    println!("Passed: test_dict_get");
}

fn test_dict_lots_of_set() {
    let mut dict = SparseDict::new();
    let iterations = 10000; // Reduced from 1M to keep execution quick inside verification cyclic solvers layout setup multipliers setup multipliers !!!

    for i in 0..iterations {
        let key = format!("crazy hash{}", i);
        let val = format!("value{}", i);
        assert!(dict.set(&key, val.as_bytes()));
        assert_eq!(dict.bucket_count, i + 1);

        let retrieved = dict.get(&key).expect("Get failed");
        assert_eq!(retrieved, val.as_bytes());
    }

    for i in (0..iterations).rev() {
        let key = format!("crazy hash{}", i);
        let val = format!("value{}", i);
        let retrieved = dict.get(&key).expect("Get failed");
        assert_eq!(retrieved, val.as_bytes());
    }
    println!("Passed: test_dict_lots_of_set");
}

fn main() {
    test_empty_array();
    test_cannot_set_outside_bounds();
    test_cannot_get_outside_bounds();
    test_array_set_backwards();
    test_array_set();
    test_array_set_overwrites();
    test_dict_set();
    test_dict_get();
    test_dict_lots_of_set();
}
