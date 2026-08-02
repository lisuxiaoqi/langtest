/*
 *  Continuation Passing Style是一种编程思想。
 *  CPS 是一种接力调用方式，每个函数都显式附带‘下一步函数’，
 *  把传统的树状栈式调用打平为顺序推进。它的核心好处是解耦了 CPU 线程栈：
 *      即便函数被挂起，唤醒后只需触发续体即可直接开展下一步，无需在线程栈上维护上下文，
 *      从而以极低的空间代价实现无栈挂起与高效异步。
 *
 *  在一些无return的场景也适用，比如macro_rules!没有返回值。tt_call就是利用CPS思想实现了macro_rules!的调用传递
 *
 *  注意CPS的理念中，Tail Call是非常重要的一部分，next代表的是业务逻辑的剩余部分，要放在调用的最后，
 *  也就是Tail Position，next不是普通的函数，而应该设计为next调用了之后就不会再返回的思想。
 *  这种情况下编译器或者虚拟机就会Tail Call Optimization，节省掉栈调用空间，直接跳转到下一个函数地址
 * */

/*
 *      let x = add1(3);
 *      let y = double(x);
 *      println!("{}", y);
 * */

//把以上函数调用改成Continuation Passing Style模式
//

fn add1(n: u8, next: impl FnOnce(u8)) {
    println!("enter add1");
    next(n + 1);
    println!("leave add1");
}

fn double(n: u8, next: impl FnOnce(u8)) {
    next(n * 2);
}

fn compute(n: u8, next: impl FnOnce(u8)) {
    add1(n, |x| {
        double(x, next);
    });
}

#[test]
fn test_cps() {
    compute(3, |v| println!("{}", v));
}
