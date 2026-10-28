use std::ops::Deref;

/*
    ref关键字的使用：
        ref关键字在左边，以下二者是等同的：
            let ref r = 3;
            let r = &3;
*/
#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[test]
fn test_ref() {
    //ref基本用法，ref关键字等同于&
    let ref r1 = 3;
    let r2 = &3;
    println!("ref_c1 equals ref_c2: {}", *r1 == *r2);

    //ref可以用在模式匹配中
    let point = Point { x: 10, y: 20 };
    let copy_of_x = {
        //模式匹配语法，见basic_let.rs
        //等同于let ref ref_to_x = point.x;
        let Point {
            x: ref ref_to_x,
            y: _,
        } = point;
        *ref_to_x
    };
    println!("copy_of_x:{}", copy_of_x);

    //ref和mut关键字一起使用
    let mut mutable_point = point;
    {
        let Point {
            x: _,
            y: ref mut mut_ref_to_y,
        } = mutable_point;
        //mut_ref_to_y是mutable_point.y的引用,等同于:
        //let mut_ref_to_y = &mut mutable_point.y
        //修改会导致mutable_point.y变动
        *mut_ref_to_y = *mut_ref_to_y + 1;
    }
    println!("mutable_point:{:#?}", mutable_point);

    //ref和mut关键字一起使用例子2
    let mut mut_tuple = (Box::new(3u32), 5u32);
    {
        let (_, ref mut last) = mut_tuple;
        *last += 1;
    }
    println!("mut_tuple:{:#?}", mut_tuple);
}

#[test]
fn test_ref_ptr() {
    let i = 3;
    println!("address of i:{:#p}", &raw const i);
    //每创建一个ref，起始就是新分配了一个ref内存
    let ri = &i;
    println!("address of ri:{:#p}", &raw const ri);
    let ri2 = &i;
    println!("address of ri2:{:#p}", &raw const ri2);

    //ref 本身是copy属性，赋值也会生成新的ref变量
    let ri3 = ri2;
    println!("address of ri3:{:#p}", &raw const ri3);
    println!("address of ri2:{:#p}", &raw const ri2);
}

// *操作符有两种处理方式：
//  1. 如果操作的是原始引用，比如&T, &mut T,
//     则*(&T)操作符会类似于c的处理，直接操作内存place，读取或写入数据
//  2. 如果操作的是实现了Deref的Type， 比如*T,
//     则等同于*(T.deref())->*(&T::Target)，得到Target的内存place，读取或写入数据
//
#[test]
fn test_ref_op() {
    let mut x = 3;
    let y = &mut x;
    *y = *y + 3;

    //foo要求&Ptr能够转化为&str
    fn poo<Ptr: Deref<Target = str>>(p: Ptr) {
        println!("input str:{}", &*p);
    }

    //这里利用了Deref的实现：把&&T可以转化为&T，也就是&T默认实现了Deref Trait
    //也就是&str实现了Deref Trait，可以把&&str转化为&str
    /*
        impl<T: ?Sized> const Deref for &T {
            type Target = T;

            #[rustc_diagnostic_item = "noop_method_deref"]
            fn deref(&self) -> &T {
                *self
            }
        }
    */
    poo("hello world");
}

//&mut是独占可变引用，&是共享引用
//在独占期间，不能存在其他访问，哪怕是直接修改mut对象也不行
#[test]
fn test_ref_uniq() {
    struct MyT {
        a: i32,
        b: i32,
    }
    let mut s = MyT { a: 10, b: 10 };
    s.a = 20;
    println!("Directly update s:{}", s.a);

    let rs = &mut s;
    rs.a = 30;
    println!("update a by mut ref:{}", rs.a);

    //引用的独占可变性必须要保障，不能直接修改s
    //s.a = 20;
    rs.b = 30;
}
