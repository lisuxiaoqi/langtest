macro_rules! show_tt {
    ($s:tt)=>{
        println!("one tt:{}", stringify!($s));
    };
    (($($s:tt)*)) => {
        $(
        println!("{}", stringify!($s));
        )*
    };
}

#[test]
fn test() {
    show_tt!({1, 2, 3});
    show_tt!(((1, 2), 3));
    show_tt!((1 2 3));
}
