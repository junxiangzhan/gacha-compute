use core::panic;
use std::{
    collections::BinaryHeap,
    cmp::{PartialEq, Eq, PartialOrd, Ord, Ordering},
};

struct HeapEntry<V, C> {
    value: V,
    cost: C,
}

impl<V, C> PartialEq for HeapEntry<V, C>
where C: Eq {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl<V, C> Eq for HeapEntry<V, C>
where C: Eq {}

impl<V, C> PartialOrd for HeapEntry<V, C>
where C: Ord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<V, C> Ord for HeapEntry<V, C>
where C: Ord {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost) // Reverse the order for min-heap
    }
}


pub fn operate_all<V, C: PartialEq + PartialOrd + Ord + Clone, F: Fn(V, V) -> V, G: Fn(&V) -> C>(operands: Vec<V>, operate: F, cost: G) -> V {
    if operands.is_empty() {
        panic!("No operands provided");
    }

    let into_heap_entry = |value: V| HeapEntry {
        cost: cost(&value),
        value,
    };

    let heap_entries = operands.into_iter().map(into_heap_entry).collect::<Vec<_>>();
    let mut heap = BinaryHeap::from(heap_entries);
    
    while heap.len() > 1 {
        let mut entry1 = heap.pop().unwrap();
        let entry2 = heap.pop().unwrap();

        entry1.value = operate(entry1.value, entry2.value);
        entry1.cost = cost(&entry1.value);

        heap.push(entry1);
    }

    heap.pop().unwrap().value
}

pub fn power_decompose<T: Clone, F: Fn(T, T) -> T>(base: T, exponent: usize, operate: F) -> Vec<T> {
    if exponent <= 8 {
        return power_decompose_hard(base, exponent, operate);
    }

    let mut operands = Vec::new();
    let mut remaining = exponent;
    let mut current = base;
    
    loop {
        let pow = remaining & 0b111; // Get the last 3 bits (modulo 8)
        remaining >>= 3; 

        if pow > 0 {
            operands.extend(power_decompose_hard(current.clone(), pow, &operate));
        }

        if remaining == 0 {
            break;
        } else {
            current = operate(current.clone(), current);
            current = operate(current.clone(), current);
            current = operate(current.clone(), current);
        }
    }

    operands
}

fn power_decompose_hard<T: Clone, F: Fn(T, T) -> T>(base: T, exponent: usize, operate: F) -> Vec<T> {
    match exponent {
        0 => vec![],
        1 => vec![base],
        2 => vec![base.clone(), base],
        3 => vec![base.clone(), base.clone(), base],

        4 => {
            let b2 = operate(base.clone(), base.clone());
            vec![b2.clone(), b2]
        },

        5 => {
            let b2 = operate(base.clone(), base.clone());
            vec![b2.clone(), b2, base]
        },

        6 => {
            let b2 = operate(base.clone(), base.clone());
            let b3 = operate(b2.clone(), base.clone());
            vec![b3.clone(), b3]
        },

        7 => {
            let b2 = operate(base.clone(), base.clone());
            let b3 = operate(b2.clone(), base.clone());
            vec![b3.clone(), b3, base]
        },

        8 => {
            let b2 = operate(base.clone(), base.clone());
            let b4 = operate(b2.clone(), b2.clone());
            vec![b4.clone(), b4]
        },

        _ => unreachable!(),
    }
}