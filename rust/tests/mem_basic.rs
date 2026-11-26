#![allow(unused)]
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

   Rust允许的 cast 规则
          裸指针之间可以自由转换：
          *const T  as  *const U   // ✓ 裸指针之间随意转
          *mut T    as  *mut U     // ✓
          *const T  as  *mut T     // ✓

          引用不能直接跨类型转：
          &T  as  *const U   // ✗ 不允许，类型差距太大
          &T  as  *const T   // ✓ 引用转同类型裸指针可以

          ---
          所以两步 cast 的原理
          &clo             // &ClosureType（引用）
          as *const _      // → *const ClosureType（引用转同类型裸指针，合法）
          as *const ()     // → *const ()（裸指针转裸指针，合法）
          每一步都满足规则，所以整体合法。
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

//move是把内存从旧的位置按位拷贝到新的位置
//旧的位置编译器禁止访问，但其实可以unsafe访问
//move过程中，不会发生drop，即不会调用drop函数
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

// move和mut在内存中的区别：
//      move是把内存按位拷贝到另一个位置
//      mut则是在原有的内存位置上修改
//
//对于一个&mut的值，不能执行move操作
//只有拥有所有权，才可以执行move
//
//可以对一个struct部分move，剩余部分会自动被drop，但要求struct没有实现Drop才行·
#[test]
fn test_mut_move() {
    struct S {
        sv: String,
        iv: Droppable,
    }

    struct Droppable(i32);
    impl Drop for Droppable {
        fn drop(&mut self) {
            println!("Droppable is dropping");
        }
    }

    fn can_move(s: S) {
        //sv被move了, 因为s拥有所有权
        let new_str = s.sv;
        println!("get new String:{}", new_str);
        //s.sv已经被move了
        //println!("old String value:{}", &s.sv);
        //但是s.iv依然还在
        println!("old int value:{}", s.iv.0);

        //s虽然可以部分 move, 但并不影响系统的自动drop，
        //系统会把剩下的部分drop掉
        //Droppable在这里被Drop
    }

    //但是如果为S实现了Drop，则不能部分move，编译器会禁止，因为移出字段会留下"空洞"，drop 遇到空洞无法运行
    //impl Drop for S{}

    let s = S {
        sv: "hello".into(),
        iv: Droppable(10),
    };
    can_move(s);
    println!("end can_move");

    //对mut的引用，则不可能move
    fn cannot_move(s: &mut S) {
        //s没有所有权, 不能move, 不能部分move
        //let new_str = s.sv;
        //println!("get new String:{}", new_str);
    }
}

// deref后的结果不能move
// 因为move后，原有的数据所有权会消失
#[allow(unused)]
#[test]
fn test_deref_move() {
    struct S;

    let s = S {};
    let rs = &s;
    //对解引用的结果move会失败
    //let new_s = *rs;
}

//测试函数指针
/*
*. 函数没有普通意义的内存地址。只能用fn_name as *const () 获取指针地址，不能用&raw const f的方式，
  &raw const f 要求 f 是一个可以取地址的内存位置（place expression）。函数不是数据，没有普通意义上的内存地址
*. 把地址转化为函数指针，只能是mem::transmute
*. 函数指针是：fn ([P,])->R的方式定义
*. 闭包的函数指针
   * 闭包没有具体的类型名，是编译器生成的内部类型，只能由编译器推断
                  //let clo = || println!("hello");
                  // 编译器内部生成类似：
                  // struct Closure_xyz {}  // 名字是编译器生成的，程序员不可见
                  // impl Fn() for Closure_xyz { ... }

                  两个签名完全相同的闭包，类型也不同：

                  let a = || println!("a");
                  let b = || println!("b");
                  // a 和 b 的类型不同，即使签名一样
   * 闭包并不是函数，而是实现了impl Fn/FnMut/FnOnce的数据类型，有自己的地址
   * 没有捕获环境变量的闭包，可以当函数指针使用，捕获了的就不行
*/
#[test]
fn test_func_pointer() {
    fn f1() {
        println!("f1 called");
    }
    fn f2() {
        println!("f2 called");
    }

    //正常调用
    println!("--call by function name");
    f1();

    //函数指针可以copy赋值
    println!("--call by function copy");
    let f1_copy = f1;
    f1_copy();
    f1();

    //&raw const 用于数据，函数地址用 fn_name as *const () 获取
    println!("--call by function pointer");
    let fp1 = f1 as *const ();
    println!("function address:{:p}", fp1);

    //把地址转化为函数指针，只能是使用transmute
    let fp1_cast = unsafe { core::mem::transmute::<*const (), fn()>(fp1) };
    fp1_cast();

    //定义一个函数，可以接收函数指针
    fn fn_wrapper(f: fn()) {
        f();
    }
    println!("--call by function pointer as parameter");
    fn_wrapper(f1);
    fn_wrapper(f2);
    fn_wrapper(fp1_cast);

    //闭包不是函数，是impl Fn/FnMut/FnOnce的结构
    let clo = || {
        println!("closure called");
    };
    clo();

    //闭包和函数不同，闭包可以理解为有自己的内存，可以获取地址
    //直接获取闭包地址，可以看到闭包类型是imp Fn/FnOnce/FnMut
    //每个闭包都是一个独一无二的匿名结构体，编译器生成，无法命名
    let clo_addr = &raw const clo;
    println!("closure address:{:p}", clo_addr);

    //无类型转换后转换不回来了，因为闭包的类型是只有编译器知道
    let clo_addr_1 = &clo as *const _ as *const ();
    println!("closure address:{:p}", clo_addr_1);

    //没有捕获环境变量的闭包，可以当函数指针使用
    //无捕获闭包转函数指针时，编译器自动做了 coercion（隐式转换），不需要显式 cast：
    fn_wrapper(clo);

    println!("--closure can't be used as fn pointer if capped");
    let env = 3;
    let clo_cap = || {
        println!("closure with cap {} called", env);
    };
    clo_cap();
    //闭包如果捕获了环境变量，就不能当函数指针用
    //fn_wrapper(clo_cap);
}

//数组的指针，和切片的指针有所区别
//      数组的指针是普通指针，数组本身是sized，该指针只能指向同类型数组
//      而切片指针是胖指针，切片大小是未知的，切片指针可指向任意大小数组
#[test]
fn test_array_ptr() {
    let array1: [u8; 2] = [0, 1];
    let array2: [u8; 3] = [0, 1, 3];
    let mut arr_ptr: &[u8; 3] = &array2;
    //这里编译失败，[u8;2]和[u8;3]是不同类型，无法赋值
    //arr_ptr = &array1;

    //数组指针大小为普通指针，8字节
    println!(
        "size of arr_ptr:{}",
        size_of_val(&(arr_ptr as *const [u8; 3]))
    );

    //slice指针是胖指针
    //胖指针 = 数据指针（8字节）+ 长度（8字节）= 16字节
    let mut slice_ptr: &[u8] = &array1;
    println!(
        "size of slice_ptr:{}",
        size_of_val(&(slice_ptr as *const [u8]))
    );

    //可以给slice指针赋值任意长度的同类型数组
    slice_ptr.iter().for_each(|x| {
        println!("item:{}", x);
    });

    slice_ptr = &array2;
    slice_ptr.iter().for_each(|x| {
        println!("item:{}", x);
    });
}
