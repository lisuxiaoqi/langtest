#![allow(dead_code)]
mod any;

use std::cell::RefCell;

#[derive(Debug)]
struct Environment {
    user: String,
    block_number: u64,
}

impl Environment {
    fn new(user: String, block_number: u64) -> Self {
        Self { user, block_number }
    }

    fn user(&self) -> &str {
        &self.user
    }
    fn block_number(&self) -> u64 {
        self.block_number
    }
}

thread_local! {
    static GLOBAL_ENV:RefCell<Vec<Environment>> = RefCell::new(Vec::new());
}

fn push_env(env: Environment) {
    GLOBAL_ENV.with(|e| {
        e.borrow_mut().push(env);
    })
}

fn pop_env() -> Option<Environment> {
    GLOBAL_ENV.with(|e| e.borrow_mut().pop())
}

struct EnvGuard {
    active: bool,
}
fn enter_env(env: Environment) -> EnvGuard {
    push_env(env);
    EnvGuard { active: true }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        if self.active {
            pop_env().expect("Env pop");
            self.active = false;
        }
    }
}

fn with_env<F, R>(f: F) -> R
where
    F: FnOnce(&Environment) -> R,
{
    GLOBAL_ENV.with(|e| {
        let borrow = e.borrow();
        let env = borrow.last().expect("no current environment");
        f(env)
    })
}

fn print_user() {
    with_env(|env: &Environment| {
        println!("{}", env.user());
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_env() {
        push_env(Environment::new("Alice".into(), 100));

        with_env(|env| {
            assert_eq!(env.user(), "Alice");
        });

        push_env(Environment::new("Bob".into(), 200));

        with_env(|env| {
            assert_eq!(env.user(), "Bob");
        });

        pop_env();

        with_env(|env| {
            assert_eq!(env.user(), "Alice");
        });
    }

    #[test]
    fn test_raii() {
        let _guard = enter_env(Environment::new("Alice".into(), 100));
        {
            let _guard = enter_env(Environment::new("Bob".into(), 200));

            with_env(|env| {
                assert_eq!(env.user(), "Bob");
            });
        }
        with_env(|env| {
            assert_eq!(env.user(), "Alice");
        });
    }
}
