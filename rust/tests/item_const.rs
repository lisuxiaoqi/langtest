#![allow(unused)]
/*
 *       const的本质是在编译期的内联展开
 *       const有几种分类：
 *          1. free const，就是作为一个独立的const item存在
 *          2. associated const，作为一个associated item存在
 *          3. Const generics, 作为一个generic param存在
 *      作为free const的时候，匿名const， 即unamed const，常常用于：
 *          1. 编译期静态检查，利用编译期const会被展开的特性，做静态检查或运算
 *          2. 限制作用域，配合宏使用。宏生成代码的时候，往往会引进额外的item，利用uname const
 *             可以把这些外部不需要的item限制在作用域范围
 * */

/*
    const的是在编译期在每个使用处内联展开常量值，哪怕是个非copy的类型也一样,不是运行时的copy概念
    const定义变量的地方，并不会分配内存
    const 的可见范围和普通变量一样，受词法作用域限制, 但和普通变量不同的是，const 可以在同一作用域内先使用后定义


    被赋值的对象，本质就是个普通的对象，可以mut, move，可以drop
* */
#[test]
fn test_expand() {
    //定义一个非copy类型
    struct MyStruct(u32);

    //实现drop
    impl Drop for MyStruct {
        fn drop(&mut self) {
            println!("Dropping MyStruct");
        }
    }

    //let s1 = MyStruct(8);
    //let s2 = s1;
    ////MyStruct是非copy的
    //assert!(s1.0 == s2.0);

    const MY_CONST: MyStruct = MyStruct(9);
    //无法获取MY_CONST的地址
    //let ptr = &raw const MY_CONST;

    //const 在此处内联展开为 MyStruct(9)
    {
        let mut s1 = MY_CONST;
        s1.0 = s1.0 + 1;
        println!("s1 value:{}", s1.0);
        //s1作用域完成后drop
    }

    {
        let s2 = MY_CONST;
        println!("s2 value:{}", s2.0);
        //s2作用域完成后drop
    }

    //const受scope范围的影响
    {
        {
            //在当前域可以使用C1,并且可以在C1定义之前使用
            //普通变量不允许这样，const 可以，因为它是编译期展开的，没有执行顺序的概念。
            const _: u32 = C1 + 3;

            const C1: u32 = 5;
        }
        {
            const C2: u32 = 3;
            //不能使用C1
            //const _: u32 = C1 + C2;
        }

        //不能使用C1, C2
        //const _: u32 = C1 + C2;
    }

    //const可以被引用,系统会生成一个临时变量，引用的是临时变量的地址
    //场景是外部需要传入引用参数，此时取const引用做适配
    {
        const SOME_ARR: [u32; 3] = [1, 2, 3];

        fn sum_slice(slice: &[u32]) -> u32 {
            slice.iter().sum()
        }

        println!("sum of const array:{}", sum_slice(&SOME_ARR));
    }
}

/*
 *      unnamed const常常用来做类型检查，静态断言
 *      以及配合宏生成代码时，限制作用域
 * */
#[test]
fn test_unnamed() {
    trait SomeTrait {}
    struct SomeStruct;

    impl SomeTrait for SomeStruct {}

    //利用匿名const做静态类型检查
    const _: () = {
        const fn assert_some<T: SomeTrait>() {}
        assert_some::<SomeStruct>();
    };

    //利用匿名const做断言
    const _: () = assert!(std::mem::size_of::<SomeStruct>() == 0);

    //利用匿名const来配合宏生成代码，作用域限制
    {
        //定义一个生成impl的宏
        macro_rules! gen_impl {
            ($ident:ident) => {
                //定义一个unnamed const，限制无关代码的作用域
                const _: () = {
                    //辅助函数，不需要暴露
                    //会被匿名const的作用域限制
                    fn helper() {
                        println!("helper get called");
                    }

                    //生成的代码，调用辅助函数
                    //impl对类型的扩展效果是全局的，无论impl写在哪个作用域里，扩展结果都附加到类型上对外可见
                    impl $ident {
                        fn call() {
                            helper();
                        }
                    }
                };
            };
        }

        //调用宏生成代码
        gen_impl!(SomeStruct);

        //使用生成的代码
        SomeStruct::call();
    }
}
