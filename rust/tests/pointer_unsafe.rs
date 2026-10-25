use std::ptr;

struct Wrapper(u64);

//测试&raw const和&raw mut的用法
#[test]
fn test_unwrap() {
    let mut w = Wrapper(32);
    //获取wrapper的const指针，然后通过cast转化为内部数据指针, 并读取值
    let wv = unsafe { (&raw const w).cast::<u64>().read() };
    println!("wv is :{}", wv);
    println!("w is :{}", w.0);
    let wv2 = unsafe {
        //获取wrapper的可变指针，然后通过cast转化为内部数据指针
        //注意，获取可变指针的前提，是变量本身是mut，裸指针不能打破mut约束
        let wv_mut = (&raw mut w).cast::<u64>();
        *wv_mut += 1;
        *wv_mut
    };
    println!("wv is :{}", wv);
    println!("wv2 is :{}", wv2);
    println!("w is :{}", w.0);
}

//测试drop_in_place
// drop_in_place会立即调用drop函数，但是并不会释放内存
#[test]
fn test_dropinplace() {
    struct MyType {
        a: u32,
    }

    impl Drop for MyType {
        fn drop(&mut self) {
            println!("Dropping for MyType");
        }
    }

    let mut t = MyType { a: 3 };
    println!("value before drop in place:{}", t.a);
    unsafe {
        ptr::drop_in_place(&mut t);
    }
    println!("value after drop in place:{}", t.a);
}

//测试read_unaligned
//read_unaligned允许从不对齐的地址读取数据，而read必须要求对齐
//比如读一个u32数据，read要求地址必须被4整除
#[test]
fn test_unaligned() {
    let bytes = &[0x11u8, 0x22, 0x33, 0x44, 0x55, 0x66];
    let p = unsafe {
        let mut pb = bytes.as_ptr();
        println!("addr of ptr:{:#p}", pb);
        pb = pb.add(1);
        println!("addr of ptr:{:#p}", pb);
        pb
    };

    let v = unsafe { ptr::read_unaligned(p.cast::<u32>()) };
    println!("value:{:#x}", v);
}

//测试align语义，数据align有利于硬件读取, align是指数据的起始地址放在什么样的地方
//align必须是2的指数1，2，4，8...
//可以直接查看各个字段的地址以验证
#[test]
fn test_align() {
    struct MyType {
        a: u8,
        b: u16,
        c: u32,
    }

    println!("size of:{}", size_of::<MyType>());
    println!("align of:{}", align_of::<MyType>());
    let t1 = MyType { a: 1, b: 2, c: 3 };
    let base = (&raw const t1) as *const u8;
    println!("base address:{:#p}", base);
    let ptr_a = (&raw const t1.a) as *const u8;
    println!("a address:{:#p}", ptr_a);
    let ptr_b = (&raw const t1.b) as *const u8;
    println!("b address:{:#p}", ptr_b);
    let ptr_c = (&raw const t1.c) as *const u8;
    println!("c address:{:#p}", ptr_c);

    //通过next，可以看出有padding的存在
    let next = unsafe {
        let next = (base as *const MyType).add(1);
        next as *const u8
    };
    println!("next address:{:#p}", next);

    #[repr(packed)]
    struct MyType2 {
        a: u8,
        b: u16,
        c: u32,
    }
    println!("packed");
    println!("size of:{}", size_of::<MyType2>());
    println!("align of:{}", align_of::<MyType2>());
    let t1 = MyType2 { a: 1, b: 2, c: 3 };
    let base = (&raw const t1) as *const u8;
    println!("base address:{:#p}", base);
    let ptr_a = (&raw const t1.a) as *const u8;
    println!("a address:{:#p}", ptr_a);
    let ptr_b = (&raw const t1.b) as *const u8;
    println!("b address:{:#p}", ptr_b);
    let ptr_c = (&raw const t1.c) as *const u8;
    println!("c address:{:#p}", ptr_c);

    let next = unsafe {
        let next = (base as *const MyType2).add(1);
        next as *const u8
    };
    println!("next address:{:#p}", next);
}
