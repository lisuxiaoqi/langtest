/*
    测试Rc智能指针

    Rc智能指针的使用：
        1. Rc是只读的
        2. Rc的可写需要配合Mutex或者Refcell
*/

use std::{
    cell::{Cell, RefCell, UnsafeCell},
    rc::Rc,
};

//Rc可以多个所有者，是单线程只读的
#[test]
fn test_rc() {
    let shared = Rc::new(10);
    {
        //使用Rc::clone
        let s1 = Rc::clone(&shared);
        println!("Rc clone1:{}", s1);
    }
    {
        //使用obj.clone，二者是一样的
        let s2 = shared.clone();
        println!("Rc clone2:{}", s2);
    }
    println!("Rc object:{}", shared);
}

/*
 * Cell， RefCell和UnsafeCell都可以修改一个非mut对象，有如下区别：
 *
 *  Cell: 整个修改对象, 受运行时检查管理
 *  RefCell:可修改对象内部状态, 受运行时检查管理
 *  UnsafeCell:可获取指针修改内部对象，不受运行时检查管理
 * */
#[derive(Copy, Clone)]
struct Inner {
    a: u32,
    b: u32,
}
#[test]
fn test_cell() {
    let c = Cell::new(Inner { a: 1, b: 1 });
    let v = c.get();
    println!("Get Cell valud by get():a:{}, b:{}", v.a, v.b);

    c.set(Inner { a: 2, b: 2 });
    println!("Set Cell valud by set():a:{}, b:{}", c.get().a, c.get().b);
}

#[test]
fn test_refcell() {
    let rc = RefCell::new(Inner { a: 1, b: 1 });
    let mut b1 = rc.borrow_mut();
    println!("Brrow RefCell value:{}", b1.a);
    b1.a = 2;
    println!("Brrow RefCell value:{}", b1.a);
    //这部分编译期没问题，但运行时会检查，发现前面已经borrow mut,这里再次borrow mut
    //导致panic
    //rc.borrow_mut().a = 3;
    //println!("Brrow RefCell value:{}", rc.borrow().a);
}

#[test]
fn test_unsafecell() {
    let uc = UnsafeCell::new(Inner { a: 1, b: 1 });
    let pa = uc.get();
    unsafe {
        println!("Get UnsafeCell value by pointer:{}", (*pa).a);
        (*pa).a += 1;
        println!("Change UnsafeCell value by pointer:{}", (*pa).a);
    }

    //可以再次获取指针，不受运行时检查
    let pb = uc.get();
    unsafe {
        println!("Get UnsafeCell value by pointer:{}", (*pb).a);
        (*pb).a += 1;
        println!("Change UnsafeCell value by pointer:{}", (*pb).a);
    }
}

//这个例子演示了如何从底层强行的用指针修改一个原本不是mut的数据
#[test]
fn test_force_mut() {
    let a = Inner { a: 1, b: 1 };
    unsafe {
        let pa = (&raw const a) as *mut Inner;
        println!("Pointer v:{}", (*pa).a);
        (*pa).a += 1;
        println!("Pointer v:{}", (*pa).a);
    }
}

//Box的大小：取决于内部类型的大小，Box的行为和普通指针完全一样
//Box可能是普通指针，也有可能是胖指针
#[test]
fn test_box_size() {
    println!("size of box with sized :{}", size_of::<Box<u32>>());
    trait SomeTrait {}
    println!("size of box with DST :{}", size_of::<Box<dyn SomeTrait>>());
}
