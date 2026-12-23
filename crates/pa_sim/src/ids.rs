//! Stable entity ids and the slot pools that hand them out.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntityId {
    pub slot: u32,
    pub generation: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Slot<T> {
    generation: u32,
    value: Option<T>,
}

/// Bounded storage with generational ids. Iteration is in slot order, so it is the same on every machine.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pool<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
    capacity: u32,
}

impl<T> Pool<T> {
    pub fn new(capacity: usize) -> Self {
        Pool {
            slots: Vec::new(),
            free: Vec::new(),
            capacity: capacity as u32,
        }
    }

    pub fn len(&self) -> usize {
        self.slots.len() - self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn capacity(&self) -> usize {
        self.capacity as usize
    }

    pub fn is_full(&self) -> bool {
        self.len() >= self.capacity as usize
    }

    /// Returns `None` when the pool is at its cap.
    pub fn insert(&mut self, value: T) -> Option<EntityId> {
        if let Some(slot) = self.free.pop() {
            let s = &mut self.slots[slot as usize];
            s.value = Some(value);
            return Some(EntityId {
                slot,
                generation: s.generation,
            });
        }
        if self.slots.len() as u32 >= self.capacity {
            return None;
        }
        self.slots.push(Slot {
            generation: 0,
            value: Some(value),
        });
        Some(EntityId {
            slot: self.slots.len() as u32 - 1,
            generation: 0,
        })
    }

    pub fn remove(&mut self, id: EntityId) -> Option<T> {
        let s = self
            .slots
            .get_mut(id.slot as usize)
            .filter(|s| s.generation == id.generation)?;
        let value = s.value.take()?;
        s.generation = s.generation.wrapping_add(1);
        self.free.push(id.slot);
        Some(value)
    }

    pub fn clear(&mut self) {
        for i in 0..self.slots.len() {
            if let Some(id) = self.id_at(i) {
                self.remove(id);
            }
        }
    }

    pub fn get(&self, id: EntityId) -> Option<&T> {
        self.slots
            .get(id.slot as usize)
            .filter(|s| s.generation == id.generation)?
            .value
            .as_ref()
    }

    pub fn get_mut(&mut self, id: EntityId) -> Option<&mut T> {
        self.slots
            .get_mut(id.slot as usize)
            .filter(|s| s.generation == id.generation)?
            .value
            .as_mut()
    }

    /// Slots ever used; with `id_at` this walks the pool while other parts of the state are borrowed.
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub fn id_at(&self, slot: usize) -> Option<EntityId> {
        let s = self.slots.get(slot)?;
        s.value.as_ref().map(|_| EntityId {
            slot: slot as u32,
            generation: s.generation,
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = (EntityId, &T)> {
        self.slots.iter().enumerate().filter_map(|(i, s)| {
            s.value.as_ref().map(|v| {
                (
                    EntityId {
                        slot: i as u32,
                        generation: s.generation,
                    },
                    v,
                )
            })
        })
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (EntityId, &mut T)> {
        self.slots.iter_mut().enumerate().filter_map(|(i, s)| {
            let generation = s.generation;
            s.value.as_mut().map(|v| {
                (
                    EntityId {
                        slot: i as u32,
                        generation,
                    },
                    v,
                )
            })
        })
    }
}

/// Entities of a pool in order of creation. Finding the oldest is constant time on average, which matters when a
/// full pool turns over many times per tick.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AgeQueue(VecDeque<EntityId>);

impl AgeQueue {
    pub fn push<T>(&mut self, id: EntityId, pool: &Pool<T>) {
        // Those removed out of order linger until the front reaches them; swept before they can pile up.
        if self.0.len() >= pool.capacity() * 2 {
            self.0.retain(|id| pool.get(*id).is_some());
        }
        self.0.push_back(id);
    }

    pub fn pop_oldest<T>(&mut self, pool: &Pool<T>) -> Option<EntityId> {
        while let Some(id) = self.0.pop_front() {
            if pool.get(id).is_some() {
                return Some(id);
            }
        }
        None
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }
}
