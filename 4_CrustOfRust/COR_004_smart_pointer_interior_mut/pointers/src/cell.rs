use std::cell::UnsafeCell; // interior mutibility.
pub struct Cell<T> {
    value: UnsafeCell<T>,
}

impl<T> !Sync for Cell<T> {
    pub fn new(val: T) -> Self { Cell { value: UnsafeCell::new(val) } }
    pub fn set(&self, val: T) { unsafe { *self.value.get() = val } }
    pub fn get(&self) -> &T { &self.value }
}

#[cfg(test)]
mod test {
    use super::Cell;

    fn bad() {
        use std::sync::Arc;
        let x = Arc::new(Cell::new(42));
        let x1 = Arc::clone(&x);
        let x2 = Arc::clone(&x);
        std::thread::spawn(|| {
            x1.set(43);
        });

        std::thread::spawn(|| {
            x2.set(44);
        });
    }
}
