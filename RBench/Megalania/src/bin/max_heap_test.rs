use Megalania::max_heap::MaxHeap;

#[derive(Clone, Copy, Debug)]
struct TestEntry {
    pub index: u32,
    pub cost: i32,
}

impl PartialEq for TestEntry {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl PartialOrd for TestEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.cost.partial_cmp(&other.cost)
    }
}

#[test]
fn max_heap_sort_test() {
    let heap_size = 10;
    let mut heap = MaxHeap::new(heap_size, 0u32);
    let data = vec![5, 9, 1, 3, 7, 2, 8, 4, 6, 0];

    for &val in &data {
        assert!(heap.insert(val));
    }
    assert_eq!(heap.count(), heap_size);

    let mut last_val = u32::MAX;
    for _ in 0..heap_size {
        let max = heap.maximum().unwrap();
        assert!(max <= last_val);
        last_val = max;
        assert!(heap.remove_maximum());
    }
    assert_eq!(heap.count(), 0);
}

#[test]
fn max_heap_custom_struct_test() {
    let heap_size = 5;
    let mut heap = MaxHeap::new(heap_size, TestEntry { index: 0, cost: 0 });
    
    heap.insert(TestEntry { index: 0, cost: 10 });
    heap.insert(TestEntry { index: 1, cost: 50 });
    heap.insert(TestEntry { index: 2, cost: 20 });
    heap.insert(TestEntry { index: 3, cost: 40 });
    heap.insert(TestEntry { index: 4, cost: 30 });

    assert_eq!(heap.maximum().unwrap().cost, 50);
    assert_eq!(heap.maximum().unwrap().index, 1);

    assert!(heap.remove_maximum());
    assert_eq!(heap.maximum().unwrap().cost, 40);
    assert_eq!(heap.maximum().unwrap().index, 3);
}

#[test]
fn max_heap_update_maximum_test() {
    let heap_size = 5;
    let mut heap = MaxHeap::new(heap_size, TestEntry { index: 0, cost: 0 });
    
    heap.insert(TestEntry { index: 0, cost: 10 });
    heap.insert(TestEntry { index: 1, cost: 50 });
    heap.insert(TestEntry { index: 2, cost: 20 });
    
    assert_eq!(heap.maximum().unwrap().cost, 50);

    // Update the maximum element directly in the store, then call update_maximum
    heap.store[0].cost = 5; // make it the smallest
    assert!(heap.update_maximum());

    // The maximum should now be 20
    assert_eq!(heap.maximum().unwrap().cost, 20);
}

fn main() {}