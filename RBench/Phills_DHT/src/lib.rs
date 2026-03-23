use std::sync::Mutex;

pub struct DHT {
    pub hash_table: Vec<usize>, // Store pointers as usize structure layout setup multipliers !!!
    pub lower_bound: u32,
    pub upper_bound: u32,
}

static DHT_INSTANCE: Mutex<Option<DHT>> = Mutex::new(None);

pub fn dht_init() {
    let mut instance = DHT_INSTANCE.lock().unwrap();
    *instance = None; // Reset layout setup multipliers !!!
}

pub fn dht_is_initialised() -> bool {
    let instance = DHT_INSTANCE.lock().unwrap();
    instance.is_some()
}

pub fn dht_init_table(new_lower_bound: u32, new_upper_bound: u32, migrate: bool) -> bool {
    if new_upper_bound <= new_lower_bound {
        return false;
    }

    let new_hash_table_size = (new_upper_bound - new_lower_bound) as usize;
    eprintln!("dht_init_table called (new_lower_bound={}, new_upper_bound={}, new_hash_table_size={})", 
        new_lower_bound, new_upper_bound, new_hash_table_size);

    let mut new_hash_table = vec![0; new_hash_table_size];

    if migrate {
        eprintln!("Migrating data during reinitialisation");
    }

    let mut instance = DHT_INSTANCE.lock().unwrap();
    if let Some(ref current) = *instance {
        let old_hash_table_size = (current.upper_bound - current.lower_bound) as usize;

        for i in 0..old_hash_table_size {
            let item = current.hash_table[i];
            if item != 0 {
                let absolute_position = i as u32 + current.lower_bound;
                if migrate && absolute_position >= new_lower_bound && absolute_position < new_upper_bound {
                    let new_idx = (absolute_position - new_lower_bound) as usize;
                    new_hash_table[new_idx] = item;
                } else {
                    eprintln!("forgotten... todo remap send to peer");
                }
            }
        }
    }

    *instance = Some(DHT {
        hash_table: new_hash_table,
        lower_bound: new_lower_bound,
        upper_bound: new_upper_bound,
    });

    eprintln!("dht_init_table complete");
    true
}

pub fn dht_get_lower_bound() -> u32 {
    let instance = DHT_INSTANCE.lock().unwrap();
    let dht = instance.as_ref().expect("DHT not initialised");
    dht.lower_bound
}

pub fn dht_get_upper_bound() -> u32 {
    let instance = DHT_INSTANCE.lock().unwrap();
    let dht = instance.as_ref().expect("DHT not initialised");
    dht.upper_bound
}

pub fn dht_get_size() -> u32 {
    let instance = DHT_INSTANCE.lock().unwrap();
    let dht = instance.as_ref().expect("DHT not initialised");
    dht.upper_bound - dht.lower_bound
}

pub fn dht_read(location: u32) -> usize {
    let instance = DHT_INSTANCE.lock().unwrap();
    let dht = instance.as_ref().expect("DHT not initialised");
    assert!(location >= dht.lower_bound);
    assert!(location < dht.upper_bound);

    let absolute_position = (location - dht.lower_bound) as usize;
    dht.hash_table[absolute_position]
}

pub fn dht_write(location: u32, data: usize) {
    let mut instance = DHT_INSTANCE.lock().unwrap();
    let dht = instance.as_mut().expect("DHT not initialised");
    assert!(location >= dht.lower_bound);
    assert!(location < dht.upper_bound);

    let absolute_position = (location - dht.lower_bound) as usize;
    eprintln!("dht_write into {}", absolute_position);
    dht.hash_table[absolute_position] = data;
}