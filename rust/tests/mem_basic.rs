use std::ops::Deref;

/*
*详细解释了在rust中的以下概念
   内存, 保存值的物理内存
   symbol, 内存的别名
   地址, 内存的地址
   引用, 内存地址的一种形式
   deref, 通过内存地址获取内存的操作
   auto deref，编译器在执行.运算符和coercion类型转化的时候，会自动递归执行deref，本质是内存地址链式回溯
   Deref Trait，本质还是通过内存地址获取内存的操作，属于deref的特殊场景，由于某些地址被包装成Type， 比如Box，
                因此需要对Type执行解引用操作，这里的Type往往是某种特殊的指针

                但Deref Trait由于可以转换类型，已经不限于代表特殊的指针，decorator模式也大量使用，用于实现从
                Decorator到Inner的格式转换
* */
#[test]
fn test_basic() {
    struct MyType {
        a: u8,
        b: u8,
    }

    //1. 内存：分配了MyType
    //2. Symbol: s代表这片内存，可以直接操作s
    let s = MyType { a: 1, b: 1 };

    println!("op by symbol:{}", s.a);
    //查看内存地址
    println!("addr of mem:{:#p}", &raw const s);

    //3.  地址：reference本质就是地址类型的一种
    //地址也分很多类型：
    /*
        语法	        结果类型	         含义
        &v	                &T	        普通共享引用
        &mut v	           &mut T	    普通可变引用
        &raw const v	  *const T	    裸常量指针
        &raw mut v	       *mut T	    裸可变指针
    */
    let ref_s = &s;

    //ref得到的地址，就是内存的地址
    println!("addr by ref:{:#p}", ref_s as *const MyType);

    //4. deref: ref要操作指向内存，需要deref一元操作符*
    println!("op by deref mannually:{}", (*ref_s).b);

    //deref操作符，只会deref一次
    let ref_of_ref_s = &ref_s;
    println!(
        "single deref operator won't work recursively:{:#p}",
        *ref_of_ref_s as *const MyType
    );
    println!("op by multi deref:{}", (*(*ref_of_ref_s)).b);

    //5. auto deref，有两种场景，会发生auto deref，即编译器自动解引用:
    //a. 在.运算符，比如f.method(), f.field时
    //b. 在coercion场景，即编译器发现目标指针与当前指针不匹配时，会自动解引用

    //auto deref: 利用.操作符自动解引用
    //ref_s.b == (*ref_s).b
    println!("op by auto deref:{}", ref_s.b);

    //auto deref会循环调用多次
    //ref_of_ref_s.b == (*(*ref_of_ref_s)).b
    println!("op by auto deref recursively:{}", ref_of_ref_s.b);

    //创建一个可以转化为MyType的Wrapper
    struct Wrapper(MyType);
    impl Deref for Wrapper {
        type Target = MyType;

        fn deref(&self) -> &Self::Target {
            println!("--Wrapper Deref get called");
            &self.0
        }
    }

    //验证Deref实现
    let w = Wrapper(s);
    //对*w的过程，其实是*(w.deref())的过程, 最终得到的是*&MyType，也就是MyType
    println!("op by deref trait mannually:{}", (*w).a);

    //.运算符会在auto deref过程中使用deref trait
    //
    //w类型是没有a的，编译器这里做了两步：
    //1. autoderef， w.a->(*w).a
    //2. *w == *(w.deref()) = *(&MyType),最终得到MyType.a
    //补充：字段访问只有 auto-deref，没有 auto-ref
    println!("op by auto deref with deref trait:{}", w.a);

    struct WrapperOfWrapper(Wrapper);
    impl Deref for WrapperOfWrapper {
        type Target = Wrapper;

        fn deref(&self) -> &Self::Target {
            println!("--WrapperofWrapper Deref get called");
            &self.0
        }
    }

    //解引用操作符*手动调用时，只会解引用一次
    let wow = WrapperOfWrapper(Wrapper(MyType { a: 1, b: 1 }));
    println!(
        "signle deref operator won't work recursively:{}",
        std::any::type_name_of_val(&(*wow))
    );

    //手动多次调用解引用
    println!("op by multi deref trait mannually:{}", (*(*wow)).a);

    //自动解引用就会多次调用*操作符
    //wow.a == (*wow).a == (*(wow.deref())).a == (*(&Wrapper)).a == Wrapper.a
    //== (*(Wrapper.deref())).a == (*(&MyType)).a = MyType.a
    //也就是wow.a = (*(*wow)).a
    println!("op by auto deref with deref trait recursively:{}", wow.a);
    /*
     *  coercion场景
     * */
    //coercion是在类型转化场景
    fn receiver(s: &MyType) {
        println!("op by coercion:{}", s.a);
    }

    //检测到&WrapperOfWrapper类型和&MyType不匹配，
    //于是开始autoderef递归流程，转化类型
    //&WrapperOfWrapper → &Wrapper → &MyType
    receiver(&wow);
}

#[allow(unused)]
#[test]
fn test_move() {
    #[repr(C)]
    struct MyType {
        a: u8,
        b: u8,
    }

    impl Drop for MyType {
        fn drop(&mut self) {
            println!("Drop MyType with value:{}", self.a);
        }
    }

    println!("size of MyType:{}", size_of::<MyType>());
    println!("align of MyType:{}", align_of::<MyType>());

    let s = MyType { a: 1, b: 1 };
    let addr = unsafe {
        let ptr = (&raw const s).cast::<u16>();
        println!("read pointer directly:{:#x}", *ptr);
        ptr as usize
    };

    //move s to to_s
    let mut to_s = s;
    to_s.a += 1;
    println!("ownership to new one:{}", to_s.a);
    unsafe {
        let ptr = (&raw const to_s).cast::<u16>();
        println!("read pointer directly:{:#x}", *ptr);
    };

    //失去所有权的值无法再访问
    //println!("old value cannot be visited L{}", s.a);

    //但还在内存中, 只是无法访问了
    unsafe {
        let ptr = addr as *const u16;
        println!("read pointer directly:{:#x}", *ptr);
    }

    //Drop也只会由新的owner调用一次
    drop(to_s);

    //覆盖不同于move，旧值会调用Drop，新值自然释放也会调用Drop
    {
        let mut s_old = MyType { a: 4, b: 4 };
        s_old = MyType { a: 5, b: 5 };
    }
}
