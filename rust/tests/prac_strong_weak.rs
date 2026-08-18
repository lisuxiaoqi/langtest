use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

/*
 *  强引用，弱引用的练习
 *      Rc clone的时候，strong_count自动增1, drop时减1
 * */
struct Person {
    name: String,
}

#[test]
fn test_strong_count() {
    let alice = Person {
        name: "Alice".to_string(),
    };

    let a = Rc::new(alice);
    println!("strong count:{}", Rc::strong_count(&a));
    let b = Rc::clone(&a);
    println!("strong count:{}", Rc::strong_count(&a));
    {
        let c = Rc::clone(&a);
        println!("c:{}", c.name);
        println!("strong count:{}", Rc::strong_count(&a));
    }
    println!("strong count:{}", Rc::strong_count(&a));
    drop(a);
    println!("strong count:{}", Rc::strong_count(&b));
}

struct Person2 {
    name: String,
    parent: Option<Weak<RefCell<Person2>>>,
    child: Option<Rc<RefCell<Person2>>>,
}

#[test]
fn test_weak() {
    let alice = Rc::new(RefCell::new(Person2 {
        name: "Alice".to_string(),
        parent: None,
        child: None,
    }));

    let bob = Rc::new(RefCell::new(Person2 {
        name: "Bob".to_string(),
        parent: None,
        child: None,
    }));

    println!("strong = {}", Rc::strong_count(&alice));
    println!("weak = {}", Rc::weak_count(&alice));

    alice.borrow_mut().child = Some(Rc::clone(&bob));
    bob.borrow_mut().parent = Some(Rc::downgrade(&alice));

    let borrow_parent = bob.borrow().parent.as_ref().unwrap().upgrade();
    if let Some(parent) = borrow_parent {
        println!("Bob's parent is {}", parent.borrow().name);
    }
    println!("strong = {}", Rc::strong_count(&alice));
    println!("weak = {}", Rc::weak_count(&alice));
}

struct PersonFault {
    name: String,
    parent: Option<Weak<RefCell<PersonFault>>>,
    child: Option<Rc<RefCell<PersonFault>>>,
}

#[test]
fn test_rc_fault() {
    let alice = Rc::new(RefCell::new(PersonFault {
        name: "Alice".to_string(),
        parent: None,
        child: None,
    }));

    let bob = Rc::new(RefCell::new(PersonFault {
        name: "Bob".to_string(),
        parent: None,
        child: None,
    }));

    println!("alice strong = {}", Rc::strong_count(&alice));
    println!("bob strong = {}", Rc::strong_count(&bob));

    alice.borrow_mut().child = Some(Rc::clone(&bob));
    bob.borrow_mut().parent = Some(Rc::downgrade(&alice));
    println!("alice strong = {}", Rc::strong_count(&alice));
    println!("bob strong = {}", Rc::strong_count(&bob));

    let ref_p = bob.borrow().parent.as_ref().unwrap().upgrade();
    if let Some(parent) = ref_p {
        println!("Bob's parent is {}", parent.borrow().name);
        println!("alice strong = {}", Rc::strong_count(&alice));
        println!("bob strong = {}", Rc::strong_count(&bob));
    }
    println!("alice strong = {}", Rc::strong_count(&alice));
    println!("bob strong = {}", Rc::strong_count(&bob));

    let watcher = Rc::downgrade(&alice);
    drop(alice);
    match watcher.upgrade() {
        Some(_) => println!("Alice is alive"),
        None => println!("Alice has been dropped"),
    }
}

#[derive(Default)]
struct Node {
    value: i32,
    parent: Option<Weak<RefCell<Node>>>,
    children: Vec<Rc<RefCell<Node>>>,
}

impl Node {
    fn new(value: i32) -> Self {
        Self {
            value,
            parent: Default::default(),
            children: Default::default(),
        }
    }

    fn insert(parent: Rc<RefCell<Node>>, child: Rc<RefCell<Node>>) {
        parent.borrow_mut().children.push(Rc::clone(&child));

        child.borrow_mut().parent = Some(Rc::downgrade(&parent));
    }

    fn show_parent(node: &Node) {
        if let Some(parent) = node.parent.as_ref().unwrap().upgrade() {
            println!("{} parent is {}", node.value, parent.borrow().value);
        }
    }
}

#[test]
fn test_tree() {
    let root = Rc::new(RefCell::new(Node::new(1)));
    let node2 = Rc::new(RefCell::new(Node::new(2)));
    let node3 = Rc::new(RefCell::new(Node::new(3)));
    Node::insert(Rc::clone(&root), Rc::clone(&node2));
    Node::insert(Rc::clone(&root), Rc::clone(&node3));
    let node4 = Rc::new(RefCell::new(Node::new(4)));
    let node5 = Rc::new(RefCell::new(Node::new(5)));
    Node::insert(Rc::clone(&node2), Rc::clone(&node4));
    Node::insert(Rc::clone(&node2), Rc::clone(&node5));
    Node::show_parent(&node4.borrow());
    Node::show_parent(&node2.borrow());

    println!("root strong count:{}", Rc::strong_count(&root));
    println!("root weak count :{}", Rc::weak_count(&root));
}
