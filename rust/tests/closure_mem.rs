//测试closure对外部变量的move和copy行为：
//闭包的 size 只取决于捕获的外部变量，内部定义的变量不算,
//闭包结构体就像一个函数的"上下文快照"，只存调用前需要准备好的数据（捕获值）。
//而内部变量在调用时在栈上临时创建，和普通函数一样，用完就销毁，不归闭包所有。
//
//总结：
//* 按值捕获。当有move关键字或者move行为时，通过copy或者move的方式按值捕获
//* 按引用捕获。当不需要拥有外部变量时，通过&T或者&mut T的引用方式捕获
//* 只有在&mut T捕获的情况下，闭包才需要声明为mut，即FnMut
//
//一共几种捕获情况：
//
//closure只读，外部变量为copy, 捕获外部变量:引用 &T
//closure只读，外部变量为copy, closure有move关键字，捕获外部变量:copy
//
//closure可写，外部变量为copy，捕获外部变量：引用 &mut T
//closure可写，外部变量为copy，closure有move关键字，捕获外部变量：copy
//
//closure只读，外部变量为move, 捕获外部变量:引用 &T
//closure只读，外部变量为move, closure有move关键字，或者有move动作，捕获外部变量:move
//
//closure可写，外部变量为move, 捕获外部变量:引用 &mut T
//closure可写，外部变量为move, closure有move关键字，或者有move动作，捕获外部变量:move
#[test]
fn test_capture() {
    //closure只读：
    println!("--Outer is immutable");
    {
        //外部变量为copy
        println!("----Outer is copy");
        {
            let outer = 1u8;
            println!("outer size is:{}", size_of_val(&outer));
            //这里闭包捕获了外部变量的引用，因此输出的长度是8
            let fn_ref = || {
                println!("cap reference in closure:{}", outer);
            };
            println!("closure size cap by ref:{}", size_of_val(&fn_ref));

            println!("outer is availiable after cap:{}", outer);

            //move会导致copy，捕获的是外部变量copy,因此输出的长度是1
            let fn_move = move || {
                println!("copy value through move in closure:{}", outer);
            };
            println!("closure size cap by copy:{}", size_of_val(&fn_move));
            println!("outer is availiable after cap:{}", outer);
        }

        //外部变量为move
        println!("----Outer is move");
        {
            let outer = String::from("hello");
            println!("outer size is:{}", size_of_val(&outer));
            //这里闭包捕获了外部变量的引用，因此输出的长度是8
            let fn_ref = || {
                println!("cap reference in closure:{}", outer);
            };
            println!("closure size cap by ref:{}", size_of_val(&fn_ref));

            println!("outer is availiable after cap:{}", outer);

            //move会导致move，捕获的是外部变量move
            let fn_move = move || {
                println!("cap move in closure:{}", outer);
            };
            println!("closure size cap by move:{}", size_of_val(&fn_move));
            //outer不可再访问了，被move进了闭包
            //println!("outer is availiable after cap:{}", outer);
        }

        println!("[scenario2]: move action also cause move");
        {
            //scenario 2: 不使用move关键字，但是在闭包内部执行了move
            //效果和使用move关键字一样
            let outer = String::from("hello");
            //move操作会导致move，捕获的是外部变量move
            let fn_move = || {
                let inner = outer;
                println!("cap move in closure:{}", inner);
            };
            println!("closure size cap by move action:{}", size_of_val(&fn_move));
            //outer不可再访问了，被move进了闭包
            //println!("outer is availiable after cap:{}", outer);
        }
    }
    println!("\n--Outer is mutable");
    {
        //外部变量为copy
        println!("----Outer is copy");
        {
            let mut outer = 1u8;
            println!("outer size is:{}, value is:{}", size_of_val(&outer), outer);
            //这里闭包捕获了外部变量的引用，因此输出的长度是8
            let mut fn_ref = || {
                outer = outer + 1;
                println!("cap ref in closure:{}", outer);
            };
            println!("closure size cap by ref:{}", size_of_val(&fn_ref));
            fn_ref();

            println!("outer is changed after cap:{}", outer);

            //move会导致copy，捕获的是外部变量copy
            let mut fn_move = move || {
                outer = outer + 1;
                println!("cap copy in closure:{}", outer);
            };
            println!("closure size cap by copy:{}", size_of_val(&fn_move));
            fn_move();
            println!("outer is unchanged after cap:{}", outer);
        }

        //外部变量为move
        println!("----Outer is move");
        {
            let mut outer = String::from("hello");
            println!("outer size is:{}", size_of_val(&outer));
            //这里闭包捕获了外部变量的引用，因此输出的长度是8
            let mut fn_ref = || {
                outer = outer.to_uppercase();
                println!("cap reference in closure:{}", outer);
            };
            println!("closure size cap by ref:{}", size_of_val(&fn_ref));
            fn_ref();
            println!("outer is changed after cap:{}", outer);

            //move会导致move，捕获的是外部变量move
            let mut fn_move = move || {
                outer = outer.to_lowercase();
                println!("cap move in closure:{}", outer);
            };
            println!("closure size cap by move:{}", size_of_val(&fn_move));
            fn_move();
            //outer不可再访问了，被move进了闭包
            //println!("outer is availiable after cap:{}", outer);
        }
        println!("[scenario2]: move action also cause move");
        {
            //scenario 2: 不使用move关键字，但是在闭包内部执行了move
            //效果和使用move关键字一样
            let mut outer = String::from("hello");
            //move操作会导致move，捕获的是外部变量move
            let fn_move = || {
                outer = outer.to_uppercase();
                let inner = outer;
                println!("cap move in closure:{}", inner);
            };
            println!("closure size cap by move action:{}", size_of_val(&fn_move));
            fn_move();
            //outer不可再访问了，被move进了闭包
            //println!("outer is availiable after cap:{}", outer);
        }
    }
}

//测试closure的内存地址
//closure自身的move和copy行为
//闭包的 Copy/Move 由捕获列表决定：
//   所有捕获项都是 Copy → 闭包是 Copy；
//   任意一项不是 Copy → 闭包是 Move。
#[test]
fn test_mem() {
    //闭包捕获的是copy数据
    let mut copy = 5u32;
    let mut f_copy = move || {
        copy = copy + 5;
        println!("inner value is:{}", copy);
    };

    let mut g_copy = f_copy;
    //赋值行为也是copy，二者都可以调用
    f_copy();
    g_copy();
    println!("outer value is {}", copy);

    //闭包捕获的是move数据
    let move_v = String::from("hello");
    let f_move = move || {
        println!("cap move value:{}", move_v);
    };
    //赋值行为也是move，所有权转移
    let g_move = f_move;
    //f_move();
    g_move();

    //闭包捕获的是&mut T,由于&mut T不能copy，因此也是move_v
    let f_copy_mut = || {
        copy = copy + 5;
        println!("inner value is:{}", copy);
    };
    //赋值的行为也是move,所有权转移
    let mut g_copy_mut = f_copy_mut;
    //f_copy_mut();
    g_copy_mut();
    println!("outer value is {}", copy);
}
