use std::marker::PhantomPinned;

/*
帮助理解Pin的概念：
1. 什么是移动
2. Pin的语义


1. 什么是移动
"移动"这个词在 Rust 里描述的是所有权语义，是指值的移动，而不是内存地址搬迁。

比如：
    把x的字节原样复制到新的内存地址y，旧地址作废
    let x = String::from("hello");
    let y = x;

作废是编译器层面的所有权失效，不是内存被清零。
  内存里实际发生的：
  栈:
    x: [ ptr=0x100 | len=5 | cap=5 ]  ← 这些字节原样复制给 y，x 的字节没有被清除
    y: [ ptr=0x100 | len=5 | cap=5 ]  ← y 和 x 的栈字节完全一样

  堆 0x100: [ h | e | l | l | o ]     ← 堆数据没动
  x 的栈字节实际上还在，没有被清零，也没有被修改。

  但编译器不再允许你使用 x，而不是内存被抹掉：

  let x = String::from("hello");
  let y = x;
  println!("{}", x);  // 编译错误：use of moved value: `x`
  编译器在所有权追踪中把 x 标记为"已移走"，后续任何访问 x 的代码都拒绝编译。这是纯粹的编译期检查，运行时什么都没发生。

总结：
"移动"这个词在 Rust 里描述的是所有权语义，是指值的移动，而不是内存地址搬迁。
 move是指值的移动，比如x的值是hello，hello被移动到了y。而不是指x自己的地址移动，x的内存地址，始终是不变的。
 x的栈地址从始至终没动，动的是值的归属——"hello" 这个值原来归 x 管，现在归 y 管了

2. Pin的语义
  &mut T 为什么能移动值

  let mut a = String::from("hello");
  let mut b = String::from("world");

  mem::swap(&mut a, &mut b);  // 需要两个 &mut T
  // 现在 a="world", b="hello"，值的归属换了

  mem::replace 也一样，需要 &mut T 才能把旧值取走：
  只要能拿到 &mut T，就能把 T 的值移走。

  ---
  Pin 怎么阻止移动
  Pin<&mut T> 包裹了一个 &mut T，但对 !Unpin 的类型，它不把内部的 &mut T 暴露出来：

  let pinned: Pin<&mut MyFuture> = ...;

  // 想拿 &mut MyFuture？
  pinned.get_mut()  // 编译错误！MyFuture: !Unpin，这个方法不存在（对安全代码）

  你拿不到 &mut MyFuture，就无法调用 mem::swap、mem::replace，也无法把 MyFuture 的值移走。
  ---

  整体逻辑

  移动值 → 需要 &mut T
           ↑
  Pin<&mut T> 把 &mut T 藏起来，不给你
           ↑
  所以安全代码无法移动 Pin 住的值

  Pin 本身没有任何运行时开销，就是个包装类型，核心手段是控制 API 的可见性——藏住 &mut T，切断移动的途径。

 * */
#[test]
fn test_move() {
    struct AddrTracker;
    impl AddrTracker {
        fn check_addr(&self) {
            println!("AddrTracker addr:{:#p}", self as *const Self);
        }
    }

    let x = AddrTracker {};
    x.check_addr();

    //从AddrTracker自己的角度来看，自己的地址从x move y
    //但x本身不变
    let y = x;
    y.check_addr();
    //x这个内存地址已经不能访问了
    //x.check_addr();
}

//Unpin是一个mark trait，意思是即使这个数据被Pin住了，也可以移动
//而!Unpin则不然，被pin住了之后，禁止被自由移动
//pin设计的初衷，就是服务于Address-sensitive values，也就是需要!Unpin的数据
//
//pin只是一个library contract，也就是君子协议来保障数据不被移动，但用户完全可以通过unsafe的方式
//来移动底层数据，pin并未在编译器层面做任何魔法
#[test]
fn test_pin() {
    //通过PhantomPinned把类型标注为!Unpin
    //目前rust stable版本还不允许直接impl !Unpin for SomeType
    struct AddrTracker {
        _pin: PhantomPinned,
    }
    impl AddrTracker {
        fn check_addr(&self) {
            println!("AddrTracker addr:{:#p}", self as *const Self);
        }
    }
    let s = AddrTracker {
        _pin: PhantomPinned::default(),
    };
    s.check_addr();
}
