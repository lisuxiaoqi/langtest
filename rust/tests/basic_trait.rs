/*
范型就是一种参数类型，可以加简单理解为其他语言中的interface类型
    * 定义了trait bound的就是指定interface
    * 没有定义trait bound的就是interface{}
定义Trait的时候可以使用范型
在定义Struct的时候可以使用范型

范型Struct实现范型Trait，可以达到范围很广的实现，叫做blanket implementation，像摊子一样覆盖大一片。
*/

use std::marker::PhantomData;

trait AddTrait<T> {
    type Output;
    fn add(&self, other: T) -> Self::Output;
}

struct MyTrait<U> {
    value: U,
    add: u32,
}

impl<T, U> AddTrait<T> for MyTrait<U>
where
    T: Into<u32>,
    U: Copy,
{
    type Output = MyTrait<U>;
    fn add(&self, other: T) -> MyTrait<U> {
        let inner = self.add + other.into();
        MyTrait {
            value: self.value,
            add: inner,
        }
    }
}

#[test]
fn test_trait() {
    let t = MyTrait {
        value: "hello",
        add: 123,
    };
    let ret = t.add(100u16);
    println!("{}, {}", ret.value, ret.add);
}

//define trait for basic type
//
trait Show {
    fn show(&self);
}

impl Show for bool {
    fn show(&self) {
        eprintln!("hello Show trait for bool");
    }
}

//指定调用Trait中的接口
#[test]
fn test_type_trait() {
    let b = false;
    <bool as Show>::show(&b);
}

/*
实现 trait 时方法签名必须与 trait 定义完全一致，不能自行添加 const 或 unsafe
   也不能自行减少const或unsafe
* */
#[allow(unused)]
#[test]
fn test_trait_qualifier() {
    trait MyTrait {
        fn foo();
    }

    struct S;
    impl MyTrait for S {
        fn foo() {
            //加上unsafe编译不过
            //unsafe fn foo() {
            println!("foo is called");
        }
    }
}

//测试普通Trait特化: 不能特化
#[test]
fn test_specialize() {
    trait Size<T> {
        fn size() -> usize;
    }

    struct S;
    impl<T> Size<T> for S {
        fn size() -> usize {
            size_of::<T>()
        }
    }

    println!("size of S:{}", <S as Size<u32>>::size());

    // Trait不能特化
    //impl Size<u32> for S {
    //    fn size() -> u32 {
    //        size_of::<u32>()
    //    }
    //}
}

//实现子Trait必须实现父Trait
//如果先实现了父Trait，父Trait范型的覆盖范围很大，后续实现的子Trait，范围可以小于父Trait
//反之则不行
#[allow(unused)]
#[test]
fn test_trait_specialized() {
    trait ParentTrait {
        type Target;
        fn show(&self);
    }

    trait ChildTrait: ParentTrait {
        fn show_child(&self);
    }

    struct S<T> {
        _data: PhantomData<T>,
    };

    //parent范围大于child
    {
        //parent范围最大
        impl<T: PartialOrd> ParentTrait for S<T> {
            type Target = T;

            fn show(&self) {
                println!("parent show");
            }
        }

        //child约束了范围
        impl<T: Ord> ChildTrait for S<T> {
            fn show_child(&self) {
                println!("show_child");
            }
        }
        let s = S::<u32> {
            _data: PhantomData::default(),
        };
        s.show();
        s.show_child();

        let s = S::<f32> {
            _data: PhantomData::default(),
        };
        s.show();
        //child不能调用，因为child只能是Ord
        //s.show_child();
    }

    //parent范围小于child
    {
        struct S2<T> {
            _data: PhantomData<T>,
        };
        impl<T: Ord> ParentTrait for S2<T> {
            type Target = T;
            fn show(&self) {}
        }

        //无法对child实现一个更大范围的Trait
        // impl<T: PartialOrd> ChildTrait for S2<T> {
        //    fn show_child(&self) {}
        //}
    }
}
