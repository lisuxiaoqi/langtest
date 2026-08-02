/*
 * tt-call 是在 macro_rules! 的限制下，用 token tree 模拟 CPS 的调用协议
 *      用mini_call规范了函数的调用方式
 *      用tt_return规范了函数的转移方式
 * */

macro_rules! add1 {
    ({$n:expr}, $next:tt) => {
        //$next!($n + 1);
        tt_return! {
            $next, $n+1
        }
    };
}

macro_rules! double {
    ($n:expr, $next:tt) => {
        //$next!($n * 2);
        tt_return! {
            $next,
            $n*2
        }
    };
}

macro_rules! print {
    ($n:expr) => {
        println!("{}", $n);
    };
}

macro_rules! after_add1 {
    ($n:expr) => {
        double!($n, { print });
    };
}

macro_rules! divide {
    ({$n:expr, $m:expr}, $next:tt) => {
        tt_return! {
            $next,
            $n/$m,
            $n%$m
        }
    };
}

macro_rules! print_result{
    ($($input:expr),*)=>{
        $(
            println!("{}", $input);
        )*
    }
}

macro_rules! mini_call {
    (macro = $m:ident,
    input = ($($input:tt)*),
    ~~>$next:tt) => {
        $m!({$($input)*}, $next);
    };
}

macro_rules! invoke{
    ({$next:ident}, $($input:expr),*) => {
        $next!($($input),*);
    }
}

macro_rules! tt_return {
    ($next:tt, $($input:expr),*) => {
        invoke!($next, $($input),*);
    };
}

#[test]
fn test_tt() {
    //add1!(3, after_add1);
    mini_call! {
        macro = add1,
        input = (3),
        ~~>{after_add1}
    }

    mini_call! {
        macro = add1,
        input = (3),
        ~~>{after_add1}
    }

    //divide!(10, 3, print_result);
    mini_call! {
        macro = divide,
        input = (10,3),
        ~~>{print_result}
    }
}
