use std::{
    marker::PhantomPinned,
    ops::{Deref, DerefMut},
};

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

#[allow(unused)]
#[test]
fn test_mypin() {
    //实现一个MyPin，类似于Pin的功能
    #[allow(unused)]
    struct MyPin<Ptr> {
        pointer: Ptr,
    }

    //构造Pin和获取Ptr的通用实现
    impl<Ptr: Deref> MyPin<Ptr> {
        //unsafe。依赖于Deref的实现，Deref有可能恶意移动了Ptr所指向的Pointee
        //取决于用户自己决定
        pub const unsafe fn new_unchecked(pointer: Ptr) -> Self {
            MyPin { pointer }
        }

        //unsafe。安全性取决于Ptr
        pub unsafe fn into_inner_unchecked(self) -> Ptr {
            self.pointer
        }
    }

    //构造和获取Ptr针对Unpin的特化实现
    //在Unpin情况下，构造Pin和获取Ptr都是safe的
    //因为Unpin本身就能够移动Pointee
    impl<Ptr: Deref<Target: Unpin>> MyPin<Ptr> {
        pub const fn new(pointer: Ptr) -> Self {
            unsafe { MyPin::new_unchecked(pointer) }
        }

        pub fn into_inner(pin: MyPin<Ptr>) -> Ptr {
            pin.pointer
        }
    }

    //实现对&Pin的操作，&Pin主要操作为转化为Pin<&Target>
    //操作是safe的，因为最后的结果依然是被Pin约束，用户无法修改Pointee
    impl<Ptr: Deref> MyPin<Ptr> {
        pub fn as_ref(&self) -> MyPin<&Ptr::Target> {
            unsafe { MyPin::new_unchecked(&*self.pointer) }
        }
    }

    //实现对&mut Pin的操作，主要是转化为Pin<&mut Target>
    //重新设置Ptr，以及对Pin<&mut Pin<Ptr>>的转化
    //所有操作都是safe的，因为最终输出依然是被Ptr约束，无法破坏Pointee
    impl<Ptr: DerefMut> MyPin<Ptr> {
        pub fn as_mut(&mut self) -> MyPin<&mut Ptr::Target> {
            unsafe { MyPin::new_unchecked(&mut *self.pointer) }
        }

        //这只是一个便利接口，没有一定要提供的必要性
        pub fn as_deref_mut(pin: MyPin<&mut MyPin<Ptr>>) -> MyPin<&mut Ptr::Target> {
            unsafe { pin.into_inner_unchecked() }.as_mut()
        }

        //替换旧的Pointee，这个是safe的，因为旧的pointer指向的pointee会走正常的drop流程
        //而Pin的约束里面，是允许一个脱离Pin的Pointee走正常drop流程
        pub fn set(&mut self, value: Ptr::Target)
        where
            Ptr::Target: Sized,
        {
            *self.pointer = value;
        }
    }

    //Pin<&Ptr>的特化操作。操作是safe的，因为输出的是共享引用&，不可能改变Ptr所指向的Pointee
    //注意这个接口其实时配合前面的Pin<&Ptr::Target>使用的，这里的范性是T，已经不限于Ptr
    //而且这里传入的是self，会消化掉Pin
    impl<'a, T: ?Sized> MyPin<&'a T> {
        pub const fn get_ref(self) -> &'a T {
            self.pointer
        }

        pub unsafe fn map_unchecked<F, U>(self, func: F) -> MyPin<&'a U>
        where
            U: ?Sized,
            F: FnOnce(&T) -> &U,
        {
            let pointer = self.get_ref();
            let new_pointer = func(pointer);
            unsafe { MyPin::new_unchecked(new_pointer) }
        }
    }

    //Pin<&mut Ptr>的特化操作。
    impl<'a, T: ?Sized> MyPin<&'a mut T> {
        //这个是safe的，因为限制了Target:Unpin,
        //的到的Ptr虽然是mut，但没有破坏Pin的约定
        pub const fn get_mut(self) -> &'a mut T
        where
            T: Unpin,
        {
            self.pointer
        }

        //unsafe
        pub const unsafe fn get_unchecked_mut(self) -> &'a mut T {
            self.pointer
        }

        //safe
        pub const fn into_ref(self) -> MyPin<&'a T> {
            MyPin {
                pointer: self.pointer,
            }
        }

        pub unsafe fn map_unchecked_mut<F, U>(self, func: F) -> MyPin<&'a mut U>
        where
            U: ?Sized,
            F: for<'b> FnOnce(&'b mut T) -> &'b mut U,
        {
            let ptr = func(self.pointer);
            MyPin { pointer: ptr }
        }
    }

    impl<Ptr: Deref> Deref for MyPin<Ptr> {
        type Target = Ptr::Target;

        fn deref(&self) -> &Self::Target {
            self.as_ref().get_ref()
        }
    }

    impl<Ptr: DerefMut<Target: Unpin>> DerefMut for MyPin<Ptr> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            self.as_mut().get_mut()
        }
    }
}
