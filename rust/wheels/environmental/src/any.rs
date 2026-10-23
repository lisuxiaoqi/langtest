use std::{
    any::{Any, TypeId},
    collections::HashMap,
};

struct Environment {
    inner: HashMap<TypeId, Box<dyn Any>>,
}

impl Environment {
    fn new() -> Self {
        Self {
            inner: Default::default(),
        }
    }

    fn insert<T: Any>(&mut self, v: T) {
        self.inner.insert(TypeId::of::<T>(), Box::new(v));
    }

    fn get<T: Any>(&self) -> Option<&T> {
        let v = self.inner.get(&TypeId::of::<T>())?;
        v.downcast_ref::<T>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_env_test() {
        let mut env = Environment::new();
        env.insert(100u64);

        env.insert(String::from("hello"));

        assert_eq!(*env.get::<u64>().unwrap(), 100);

        assert_eq!(env.get::<String>().unwrap(), "hello");
    }
}
