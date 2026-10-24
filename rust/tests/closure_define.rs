/*
    闭包的使用测试

        闭包的定义
        闭包capture变量
        Fn, FnOnce, FnMut

        层级关系：
            Fn ⊆ FnMut ⊆ FnOnce
            每个 Fn 闭包一定可以作为 FnMut 或 FnOnce 使用。
            每个 FnMut 闭包一定可以作为 FnOnce 使用

        Fn:
            * 不能修改外部变量
        FnMut:
            * 可以修改闭包捕获的外部变量
        FnOnce:
            * 只能使用一次，理解为Move逻辑更适合
                *  如果闭包内存在move操作（如赋值），则会把外部变量move到闭包中对应的新所有者，
                   如果是只读操作，则不会move
                * 配合move关键字，则即使只读操作，也会move
*/

//测试闭包函数的显示定义和隐式定义
//* 显式：指定输入输出类型
//* 隐式：不指定类型
#[test]
fn test_define() {
    //显式定义闭包函数
    let add = |x: i32, y: i32| -> i32 { x + y };
    println!("add result:{}", add(1, 3));

    //隐式定义闭包函数
    let add2 = |x, y| x + y;
    println!("add2 result:{:?}", add2(1, 3));

    //部分定义类型
    let add3 = |x: i32, y| -> i32 { x + y };
    println!("add3 result:{:?}", add3(1, 3));
}

#[test]
fn test_fnmut() {
    let mut env_var = 0;

    //定义一个修改外部变量的闭包
    let mut_add = |x| {
        env_var += 1;
        x + env_var
    };

    //  定义传入闭包的函数
    // f要定义为mut，它修改了外部环境变量
    fn add<F>(mut f: F, n: i32) -> i32
    where
        F: FnMut(i32) -> i32,
    {
        f(n) + f(n)
    }

    let ret = add(mut_add, 10);
    println!("{},{}", ret, env_var);
}

/*
    FnOnce闭包，被当成FnMut使用时可以的
*/
#[test]
fn test_fnmut_move() {
    let env_var = String::from("hello world");

    let mut_mv_cl = move || {
        println!("outer env:{}", env_var);
    };

    fn test_call<F>(mut f: F)
    where
        F: FnMut(),
    {
        f()
    }

    test_call(mut_mv_cl);
    //由于move的加持，即使是闭包内是只读操作也会被转移所有权
    //println!("outer env:{}", env_var)
}

#[test]
fn test_fnonce() {
    let env_var = String::from("Hello World");
    let onceFn = || {
        let len = env_var.len();
        println!("{}", len);
        //当闭包中有明显的move动作时，会发生move
        //即使闭包没有声明move
        let _s = env_var;
    };

    onceFn();
    //使用env_var会失败
    //println!("env:{}", env_var);
}

#[test]
fn test_fnonce2() {
    let env_var = String::from("Hello World");
    let onceFn = move || {
        //当出现move关键字，即使这样的只读借用，也会导致所有权转移
        let len = env_var.len();
        println!("{}", len);
    };

    onceFn();
    //使用env_var会失败，即使闭包中只读，但是使用了move关键字
    //导致所有权转移，会编译失败
    // println!("env:{}", env_var);
}

/*
 * 当闭包发生panic时，如果闭包使用了外部的变量，会导致变量状态不完整
 * UnwindSafe trait的目的，就是告诉编译器：开发者知道这里会状态不完整，但整体业务逻辑是安全的
 * */
#[test]
fn test_unwindsafe() {
    let mut x = 10;
    let c = || {
        x = 20;
        panic!("panic");
        x
    };

    let ret = std::panic::catch_unwind(std::panic::AssertUnwindSafe(c));
    println!("error:{}", ret.is_err());
}
