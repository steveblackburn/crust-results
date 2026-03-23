pub struct MaxHeap<T> {
    pub store: Vec<T>,
    pub store_size: usize,
    pub count: usize,
}

impl<T: PartialOrd + Copy> MaxHeap<T> {
    pub fn new(size: usize, default_value: T) -> Self {
        MaxHeap {
            store: vec![default_value; size],
            store_size: size,
            count: 0,
        }
    }

    pub fn count(&self) -> usize {
        self.count
    }

    pub fn clear(&mut self) {
        self.count = 0;
    }

    fn swap(&mut self, i: usize, j: usize) {
        self.store.swap(i, j);
    }

    fn parent(&self, index: usize) -> (bool, usize) {
        if index == 0 {
            (false, 0)
        } else {
            (true, (index - 1) / 2)
        }
    }

    fn left_child(&self, index: usize) -> (bool, usize) {
        let left = index * 2 + 1;
        (left < self.count, left)
    }

    fn right_child(&self, index: usize) -> (bool, usize) {
        let right = index * 2 + 2;
        (right < self.count, right)
    }

    fn bubble_down(&mut self, mut parent: usize) {
        while let (true, left_child) = self.left_child(parent) {
            let mut largest_child = left_child;
            let (has_right, right_child) = self.right_child(parent);
            if has_right {
                if self.store[right_child] > self.store[left_child] {
                    largest_child = right_child;
                }
            }

            if self.store[largest_child] > self.store[parent] {
                self.swap(largest_child, parent);
                parent = largest_child;
            } else {
                break;
            }
        }
    }

    fn bubble_up(&mut self, mut node: usize) {
        while let (true, parent) = self.parent(node) {
            if self.store[node] > self.store[parent] {
                self.swap(node, parent);
                node = parent;
            } else {
                break;
            }
        }
    }

    pub fn insert(&mut self, value: T) -> bool {
        if self.count == self.store_size {
            return false;
        }

        let new_node = self.count;
        self.count += 1;
        self.store[new_node] = value;
        self.bubble_up(new_node);

        true
    }

    pub fn maximum(&self) -> Option<T> {
        if self.count == 0 {
            None
        } else {
            Some(self.store[0])
        }
    }

    pub fn remove_maximum(&mut self) -> bool {
        if self.count == 0 {
            return false;
        }

        self.count -= 1;
        self.store[0] = self.store[self.count];
        self.bubble_down(0);

        true
    }

    pub fn update_maximum(&mut self) -> bool {
        if self.count == 0 {
            return false;
        }

        self.bubble_down(0);

        true
    }
}
