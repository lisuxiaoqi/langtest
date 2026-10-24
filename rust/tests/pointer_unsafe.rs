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
