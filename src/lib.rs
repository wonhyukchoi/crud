use indexmap::IndexMap;

pub trait Database<K,V> {
    fn create(&mut self, key: K, value: V) -> &Self;
    fn read(&self, key: &K) -> Option<&V>;
    fn update(&mut self, key: K, value: V)-> &Self;
    fn delete(&mut self, key: &K) -> &Self;
    fn contains(&self, key: &K) -> bool {
        self.read(key).is_some()
    }
}

struct Dictionary<K, V>(IndexMap<K, V>);
impl<K, V> Database<K, V> for Dictionary<K, V> {
    fn create(&mut self, key: K, value: V) -> &Self {
        self
    }
    fn read(&self, key: &K) -> Option<&V> {
        None
    }
    fn update(&mut self, key: K, value: V)-> &Self {
        &*self
    }
    fn delete(&mut self, key: &K) -> &Self {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dummy() {}
}
