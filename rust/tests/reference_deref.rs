/*
    deref的使用：
        可以手动实现std::ops::Deref trait
        当通过*来解引用时，会触发deref
        Deref返回的是引用，因为解引用操作并不意味着获取被解引用值的所有权，而是获取对被解引用值的引用。保持Rus中所有权和借用规则的一致性
        deref可以通过*显式触发，也可以在以下情况自动触发：
           1. 当调用对象类型上不存在的方法时，编译器会尝试对对象进行解引用操作，然后调用解引用后对象的方法。
           2. 当实参类型与形参类型不匹配时，编译器会尝试对实参进行解引用操作，以便进行类型转换。


    注意，有Deref Trait，可以自动转化类型，没有Ref Trait，但是有一个AsRef Trait，需要手动调用，不是自动转化

*/

use std::{
    borrow::Borrow,
    ops::{Deref, DerefMut},
};

#[test]
fn test_deref() {
    trait CallTrait {
        fn call(&self) {
            println!("CallTrait working");
        }
    }

    impl CallTrait for u32 {}

    struct MyDeref<T> {
        value: T,
    }

    impl<T> Deref for MyDeref<T> {
        type Target = T;

        fn deref(&self) -> &Self::Target {
            println!("MyDeref is dereffing");
            &self.value
        }
    }

    impl<T> DerefMut for MyDeref<T> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            println!("MyDeref is mut  dereffing");
            &mut self.value
        }
    }

    //使用*时会调用Deref
    {
        let s = MyDeref::<u32> { value: 32 };
        println!("value:{}", *s);
    }

    //配合*修改数据时也会调用Deref
    {
        let mut s = MyDeref::<u32> { value: 32 };
        *s = 8;
        println!("value:{}", *s);
    }
    //函数调用时，不存在的函数也会自动调用Deref，写成(*s).call()显式调用也可以
    //直接写成以下也可以
    {
        let s = MyDeref::<u32> { value: 32 };
        //类似于&*s
        //先利用autoderef特性，通过*s找到内部合适的类型
        //再利用autoborrow特性，传入引用，最终就是&*s
        s.call();
        //类似于&**&s 最终得到的是 &u32
        //先对&s解引用，得到s，然后走s的autoderef和autoborrow特性
        (&s).call();
        //把调用过程显式化，先*s调用deref，再传入&
        CallTrait::call(&*s);

        //只传入&s不行
        //CallTrait::call(&s);
        //只传入*s不行
        //CallTrait::call(*s);
    }
}

//测试AsRef
//用于把一种类型以借用的方式转换成另一种类型的引用，不需要转移所有权。
#[test]
fn test_asref() {
    struct MyStruct(String);
    impl AsRef<str> for MyStruct {
        fn as_ref(&self) -> &str {
            self.0.as_str()
        }
    }

    fn greet(v: &str) {
        println!("value:{}", v);
    }

    let s = MyStruct(String::from("hello world"));
    greet(s.as_ref());
}

//测试Borrow Trait
/*
Borrow和AsRef是语义上的不同：
  Borrow表示数据不变，但是给用户一个特定的试图，该试图表示的是同一份数据
  而AsRef语义上表示的是Ref类型转换

当然这只是君子协议，取决于用户在是现实自觉遵守该语义,从代码层面没有强制限制

实现 Borrow<B> 意味着你保证：Self 和 B 的 Hash、Eq、Ord 行为完全一致。

 x == y  ⟺  x.borrow() == y.borrow()
 hash(x) == hash(x.borrow())

 AsRef 没有这个保证，只是说"我能给你一个 &T 的视图"，仅此而已。

 这个例子并不能很好的解释Borrow的特殊之处，主要还是要理解语义上的不同
*
* */
#[test]
fn test_borrow() {
    struct RecordKey(String);
    impl Borrow<str> for RecordKey {
        fn borrow(&self) -> &str {
            self.0.as_str()
        }
    }

    struct Record {
        key: RecordKey,
        value: u64,
    }

    fn find_record<'a>(records: &'a [Record], key: &str) -> Option<&'a Record> {
        records
            .iter()
            .find(|&item| Borrow::<str>::borrow(&item.key) == key)
    }

    let records = vec![
        Record {
            key: RecordKey("hello".into()),
            value: 1,
        },
        Record {
            key: RecordKey("world".into()),
            value: 2,
        },
    ];

    records.iter().for_each(|item| {
        println!("k:{}, v:{}", Borrow::<str>::borrow(&item.key), item.value);
    });

    if let Some(r) = find_record(&records, "hello") {
        println!("find value:{}", r.value);
    }
}
