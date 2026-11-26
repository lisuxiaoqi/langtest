use std::{marker::PhantomData, pin::Pin, rc::Rc};

/*
 *      HRTB: Higher Ranked Traid  Bound，出现在Trait中携带生命周期的场景
 *
 *      Monomorphization: 范型需要实例化，使用时（创建实例、调用函数），如果是Generic Trait，
 *      需要把generic parameter明确下来，把Generic Trait变成Concrete Trait。
 *
 *      当Trait携带lifetime parameter时，在monomorphization的时候， 不同的生命周期，
 *      会对应不同的Trait Type。比如Type:Trait<'a>, 当monomophization的时候，
 *      ‘a会被具体化为某个类型‘lf_some,最终得到的结果是Type: Trait<'lf_some>。
 *
 *      但存在一个问题：
 *          当Type:Trait<'if_some>的时候，Type实现的Trait就固定了，也就是Type和lf_some绑定了，
 *          如果后续想要Type调用Trait<'if_other>的函数，会编译失败，最典型的例子为：
 *          1. 定义一个Type:Trait<'a>:
 *              F:Fn(&'lf_some T)
 *          2. 使用该Type:
 *              fn foo(f:F) where F:Fn(&'lf_some T){
 *                  //第一次调用f时，就concrete了‘lf_some， F和concrete的Fn就固定了
 *                  f(&T1)
 *                  //第二次调用f时，f是有明确生命周期参数的类型，要求&T2的生命周期严格和&T1相同
 *                  f(&T2)
 *              }
 *          3. 但实际上，在函数指针和闭包环境中，T1和T2的生命周期往往不同
 *
 *      HRTB解决：
 *          在使用Type:Trait<'a>时，能够表达Type实现了Trait所有不同生命周期‘a的实例化
 *          也就是无论具体的Trait是什么生命周期，都视为Type实现了该具体的Trait
 * */
#[allow(unused)]
#[test]
fn test_hrtb() {
    // 固定 'a：只能接受同一生命周期的 &str
    fn wrapper_fixed<'a, F: Fn(&'a str)>(f: F, s: &'a str) {
        f(s);
        // let inner = String::from("world");
        // f(&inner);  // 编译失败：inner 的生命周期和 'a 不同
    }

    //加了hrtb之后，意思是F实现了任意生命周期的trait Fn
    //这里要注意的是，F要求能实现任意生命周期类型的trait Fn，也就是F不能绑定Fn的生命周期参数
    //一个绑定Trait生命周期的Type，是不能实现任意生命周期的Trait的
    fn wrapper<'b, F>(f: F, s: &'b str)
    where
        // 用hrtb，说明F实现了对应所有生命周期的Trait
        // for<'a> 可以省略，Fn(&str) 由编译器自动展开为 for<'a> Fn(&'a str)
        // 这是 Rust 对 Fn trait 的特殊处理，省略规则自动应用 HRTB
        F: for<'a> Fn(&'a str),
    {
        f(s);
        let outer = String::from("hello");
        f(&outer);
        {
            let inner = String::from("world");
            f(&inner);
        }
    }

    wrapper(
        |v: &str| {
            println!("show:{v}");
        },
        "static",
    );
}

/*
   Dyn Compatible:不是所有的Trait都是Dyn Compatible的，也就是可以写成dyn Trait的形式。

   Trait Objects Type有以下特性：
       * Trait Objects Type是一种特殊的Type，写成dyn Trait的形式，自动实现了Trait
       * Trait Objects Type在编译期间不知道背后真实的类型，存在类型擦除
       * Trait Objects Type是DST，在编译期无法知道具体的size
       * &dyn Trait是胖指针，编译期已知大小，内部包含两个指针，一个指向具体Type，一个指向vtable
       * Trait Objects Type是通过vtable实现函数调用的，因此要求实现Trait的Type,能够生成vtable

  因此以下的就是Dyn Incompatible:
       不满足Trait Objects Type的DST特性的：
           * Trait:Sized。Trait或者super trait要求是Sized的。因为Trait Objects Type无法满足要求
           * 同理，要求Self:Sized，也无法满足要求

       函数参数无法明确大小，不能在调用时完成栈上操作的：
           * 函数的出参是opaque type，比如impl Trait, 未用指针封装的Self
           * 函数的入参在非receiver位置使用未用指针封装的Self

       类型安全无法保证的：
           * Self出现在非receiver位置的作为参数的。无法保证传入的Self 和 self 是同一个具体类型

       无法通过vtable调用的函数：
           * 函数带有Type parameter，当对具体对象构建vtable时，let v:&dyn Trait = &SomeType{}时，
             带有Type paramter的函数无法实例化，也就无法构建vtable
           * Trait带有GAT。也是同一个道理，当函数参数或者返回值使用了GAT的时候，也无法构建vtable
           * 不带receiver的associated function，这类函数无法通过vtalbe访问，因为要先有receiver的胖指针，才能
             通过vtable分发请求具体的函数，没有receiver就无法找到 vtable，无法动态分发

       类型擦除的：
           * Trait带有associated constant。 关联常量是编译期的值, 而通过trait objects无法知道具体的值


    作为receiver的dyn compatible有严格要求，receiver 类型必须实现 DispatchFromDyn trait:
        * &, &mut
        * Rc, Arc, Box
        * Pin<P>。P是前面的，P必须也实现了 DispatchFromDyn

    函数可以显式的声明Self:Sized,把自己排除在dyn Trait范围，让剩余部分来满足dyn Trait。
        fn param(&self, other: Self) where Self: Sized {}这种形式，
    这样也可以达到Dyn Compatible，其中Trait Objects Type只包含合规的函数
* */
#[allow(unused)]
#[test]
fn test_dyn() {
    trait SomeTrait {
        // &Self作为非receiver入参，无法保证other和receiver self是类型相同的，not dyn compatible
        //fn in_self(&self, other: &Self)

        //&Self作为出参，也有同样类型安全问题:返回值的具体类型是否和self相同？
        //fn out_self(&self) -> &Self;

        //不带receiver self的function，无法被dyn Trait访问到
        //fn some_func();

        //Pin<P>是合法的receiver, 唯一允许嵌套的场景
        fn pin_ptr(self: Pin<Rc<Self>>);
        //多个Pin可以嵌套
        fn pin_ptr_embed(self: Pin<Pin<Rc<Self>>>);

        //其他指针的嵌套不行, 系统未实现DispatchFromDyn Trait
        //fn other_ptr(self: Rc<Box<Self>>);
    }

    struct SomeStruct;
    impl SomeTrait for SomeStruct {
        //fn in_self(&self, other: &Self) {}
        //fn out_self(&self) -> &Self { self }
        //fn some_func() {}
        fn pin_ptr(self: Pin<Rc<Self>>) {
            todo!()
        }
        fn pin_ptr_embed(self: Pin<Pin<Rc<Self>>>) {}

        //fn other_ptr(self: Rc<Box<Self>>) { todo!() }
    }

    let obj: &dyn SomeTrait = &SomeStruct {};
}

//Sized Trait
// Sized 不能手动实现，只有编译器能决定一个类型是否是Sized。
// 编译器的内置属性，表达的是"编译期大小已知"这一事实，是类型的物理属性，不是行为。
// 让用户手动实现没有意义，因为用户无法改变类型的内存布局是否已知。
//
// 对Type Parameters(Self除外)和Associated Types,默认都有Sized Trait。可以通过?Sized放宽
#[test]
fn test_sized() {
    //这段编译不过，A作为Type Parameter，要求Sized
    //而Self默认是?Sized

    //trait Super<A> {}
    //trait WithSelf: Super<Self> {}

    //改变A为?Sized
    trait Super<A: ?Sized> {}
    trait WithSelf: Super<Self> {}

    //或者改变Self为Sized
    trait Super1<A> {}
    trait WithSelf1: Super1<Self>
    where
        Self: Sized,
    {
    }
}

//Turbofish:  T::<U>()
//Path with Generic Parameter in expression must prefixed the opening bracket with ::
//Turbofish可以出现在path的segments路径中
#[allow(unused)]
#[test]
fn test_turbofish() {
    struct Outer<T> {
        _p: PhantomData<T>,
    }
    struct Val<T, U>(T, U);

    impl<T> Outer<T> {
        fn val<U>(a: T, b: U) -> Val<T, U> {
            Val(a, b)
        }
    }

    let v = Outer::<u32>::val::<u64>(32, 64);
    println!("val:a:{}, val:b:{}", v.0, v.1);
}
