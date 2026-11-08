#![allow(unused)]
//测试Trait Object和Impl Trait的区别
/*
   Impl Object是静态机制，在编译期确定具体实现
   Trait Object是动态机制，在运行时处理虚指针
* */

//测试Impl Trait
//impl Trait 在参数位置是泛型（编译期多态），在返回值位置是固定的单一类型（不透明但唯一）
//
//Impl Trait是静态机制，在编译时确定类型
//      作为输出，要求所有的返回值都是同一类型，编译期确定
//      作为输入，输入可以是多种类型，但其实等值于T:Trait模式，对每种不同的输入类型，生成一个单独的函数
//      作为输入，可以通过let f = fn_name::<Struct>方式，获取具体的函数指针，再通过函数指针调用
#[test]
fn test_impltrait() {
    trait MyTrait {
        fn show(&self);
    }
    fn input_impl(s: &impl MyTrait) {
        MyTrait::show(s);
    }

    struct S1(i32);
    impl MyTrait for S1 {
        fn show(&self) {
            println!("show S1:{}", self.0);
        }
    }

    struct S2(i32);
    impl MyTrait for S2 {
        fn show(&self) {
            println!("show S2:{}", self.0);
        }
    }

    //input的时候，能传入不同的类型
    //每次调用时，编译器根据传入的具体类型单独生成一份函数
    input_impl(&S1(3));
    input_impl(&S2(4));

    //output的时候，不能返回不同类型
    //编译器要求返回类型在编译期唯一确定，不能根据运行时条件变化
    fn output_impl(flag: bool) -> impl MyTrait {
        if flag {
            S1(3)
        } else {
            //S2(4)
            S1(3)
        }
    }

    output_impl(true);
    //打印impl trait作为返回值的函数指针
    println!("pointer of outer func:{:#p}", output_impl as *const ());
    //不能直接打印impl trait作为参数的函数指针
    //println!("pointer of outer func:{:#p}", input_impl as *const ());

    //把impl trait作为输入转为显式声明
    fn simu_input_impl<T: MyTrait>(s: &T) {
        MyTrait::show(s);
    }

    //获取某个特定类型的指针值
    //获取擦除了类型的指针,可以直接simu_input_impl::<S1>,这里故意擦除类型是为了演示类型转换
    let f = simu_input_impl::<S1> as *const ();
    //转化为函数指针
    let f_cast = unsafe { core::mem::transmute::<*const (), fn(&S1)>(f) };
    f_cast(&{ S1(3) });
}

//测试Trait Object的size
/*
    dyn Trait和&dyn Trait的区别：
        &dyn MyTrait   // 胖指针，大小 = 16字节（两个指针），编译期已知
        dyn MyTrait    // 背后的实际数据，大小编译期未知, 必须要结合指针使用
* */

#[test]
fn test_traitobj_size() {
    trait MyTrait {
        fn func1(&self);
        fn func2(&self);
    }
    struct S1 {
        v1: u16,
        v2: u16,
    }

    struct S2 {
        v1: u8,
        v2: u8,
    }

    impl MyTrait for S1 {
        fn func1(&self) {
            println!("v1 for S1:{}", self.v1);
        }

        fn func2(&self) {
            println!("v2 for S2:{}", self.v2);
        }
    }

    impl MyTrait for S2 {
        fn func1(&self) {
            println!("v1 for S1:{}", self.v1);
        }

        fn func2(&self) {
            println!("v2 for S2:{}", self.v2);
        }
    }

    let s1 = S1 { v1: 5, v2: 6 };
    let obj: &dyn MyTrait = &s1;
    //dyn Trait的大小，等同于背后struct实际的大小
    println!("size of &dyn MyTrait for S1:{}", size_of_val(&obj));
    println!("size of dyn MyTrait for S1:{}", size_of_val(&*obj));

    let s2 = S2 { v1: 5, v2: 6 };
    let obj: &dyn MyTrait = &s2;
    //dyn Trait的大小，等同于背后struct实际的大小
    println!("size of &dyn MyTrait for S2:{}", size_of_val(&obj));
    println!("size of dyn MyTrait for S2:{}", size_of_val(&*obj));
}

//测试&dyn Trait胖指针的内容
#[test]
fn test_fatpointer() {
    trait MyTrait {
        fn func1(&self);
        fn func2(&self);
    }
    struct S1 {
        v1: u16,
        v2: u16,
    }

    impl MyTrait for S1 {
        fn func1(&self) {
            println!("v1 for S1:{}", self.v1);
        }

        fn func2(&self) {
            println!("v2 for S2:{}", self.v2);
        }
    }

    let s1 = S1 { v1: 5, v2: 6 };
    let obj: &dyn MyTrait = &s1;
    //dyn Trait的大小，等同于背后struct实际的大小
    println!("size of &dyn MyTrait for S1:{}", size_of_val(&obj));
    println!("size of dyn MyTrait for S1:{}", size_of_val(obj));
}
