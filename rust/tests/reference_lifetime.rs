/*
    生命周期的使用
        * 编译器需要保证引用的声明周期，不超过对象的存活时间
        * 有显示生命周期和隐式生命周期
        * 静态引用生命周期则说明该引用全程序有效
*/
struct MyStruct<'a> {
    data: &'a str,
}

#[test]
fn test_lifetime() {
    let string_data = String::from("Hello, Rust!");
    let my_struct_instance;

    {
        let reference = &string_data;
        my_struct_instance = MyStruct { data: reference };
    }

    // 在这里，string_data 已经离开作用域，但是 my_struct_instance 中仍然包含对 string_data 的引用。
    // 由于生命周期参数 'a，Rust 确保在引用的生命周期内访问引用的数据是安全的。
    println!("{}", my_struct_instance.data);
}

#[test]
fn test_static() {
    let static_ref: &'static str;
    //let static_ref : &str;
    static_ref = "hello";

    println!("{}", static_ref)
}

/*
    impl可以按照自己的需要声明需要的生命周期，不依赖于struct定义中是否包含生命周期
*/
#[test]
fn test_impl_lifetime() {
    struct Container<T> {
        data: T,
    }

    impl<'a> Container<&'a str> {
        fn get(&self) -> &str {
            self.data
        }
    }

    let s = String::from("hello");
    let str = s.as_str();
    let c = Container { data: str };
    print!("{}", c.get());
}

/*
生命周期遮盖：同名的生命周期会覆盖外部生命周期，和变量遮盖一个道理
比如：
    struct内部数据有自己的生命周期
    struct在用引用方式调用时，也有struct的生命周期，处理不当就会互相遮盖
 * */
#[allow(unused)]
#[test]
fn test_lifetime_shadow() {
    struct Wrapper<'a> {
        name: &'a str,
    }

    impl Drop for Wrapper<'_> {
        fn drop(&mut self) {
            println!("Wrapper is dropping");
        }
    }

    impl<'a> Wrapper<'a> {
        //这里返回的‘a生命周期，是数据name的生命周期，合理
        //不是&self的生命周期
        fn get_name(&self) -> &'a str {
            self.name
        }

        //这里要求self和return，都使用name本身的生命周期
        //也就是要求self的生命周期必须和name一样长
        fn get_name2(&'a self) -> &'a str {
            self.name
        }

        //这段代码编译不过，shadow了‘a生命周期
        //在函数中显式的声明的生命周期‘a，和name中的‘a不是同一个
        //造成了生命周期的覆盖，函数的会覆盖外部name的，编译器不通过
        //fn get_name_shadow<'a>(&'a self) -> &'a str {
        //    self.name
        //}

        //换成这样可以编译过，但要求返回值的生命周期和self的生命周期一样
        //和get_name2有所不同：
        //   get_name2是要求self的生命周期必须是‘a，和值的生命周期一样
        //   而gate_name_shadow，则是要求返回值的生命周期，要和self生命周期一样，没有要求self的生命周期必须是'a
        fn get_name_shadow<'b>(&'b self) -> &'b str {
            self.name
        }
    }

    let name = "hello";
    let ret;
    {
        let w = Wrapper { name };
        ret = w.get_name();
    }
    println!("ret is ok:{}", ret);

    //代码编译不过，因为wrapper的生命周期不满足约束，没有和name一样长
    //let ret2;
    //{
    //    let w = Wrapper { name };
    //    ret2 = w.get_name2();
    //}
    //println!("ret is ok:{}", ret2);
    //
}

/*
Rust 里 'long: 'short（long 比 short 活得久），我们说 'long 是 'short 的子类型。
'static  <:  'long  <:  'short
（越靠左活得越久，是越靠右的子类型）
子类型的意思：需要 A 的地方，可以用 A 的子类型替代。


*variance:
    * covariance: 协变,子类型关系保留，长的可当短的用,比如&T、返回值位置
    * invariance：不变,子类型关系消失，不能替换，比如 &mut T 中的 T、Cell<T>
*
 &'a mut T
  ^      ^
  │      └── T 的内部：T 自身包含的生命周期
  └── T 的外部：&mut 这一层自己的生命周期 'a

 ---

 具体例子：T = &'b str

 &'a mut &'b str
  ^           ^
  │           └── 'b：T（即 &'b str）内部的生命周期
  └── 'a：&mut 这一层自己的生命周期

 - 'a 是外部：这个 &mut 指针本身能活多久
 - 'b 是内部：&mut 所指向的那个值（&'b str）里面的生命周期

 ---

 两个维度的 variance 对应这两个生命周期

 // 外部 'a 是 covariant：&mut 本身可以缩短
 // &'long mut &'b str  →  &'short mut &'b str  ✓

 // 内部 'b 是 invariant：T 内部不能替换
 // &'a mut &'long str  →  &'a mut &'short str  ✗
* */

#[allow(unused)]
#[test]
fn test_variance() {
    //covariant: 长生命周期可以当短生命周期使用

    //get_one函数的参数left和right生命周期在传入时要求一样
    //也就是使用二者中最小的那个生命周期，长点的周期被缩短成短周期了
    //也就是其中一个长周期被当成了短生命周期使用
    fn get_one<'a>(_left: &'a str, right: &'a str) -> &'a str {
        right
    }

    //长生命周期
    let left: &'static str = "hello";
    {
        //短生命周期
        let right: &str = "world";
        //长生命周期当短生命周期传入函数参数
        let ret = get_one(left, right);
        println!("get shorter lifetime:{}", ret);
    }

    //invariance:生命周期不可替换的场景。往往是出现在类型T中，
    //
    //本质是类型如果和生命周期相关，就不能改变类型，不适用长周期变短周期这样的变化
    //必须严格满足类型T的定义，也就是'b的生命周期不能变
    //'b生命周期不能变的意思， 是因为 &'a mut &'b str 中 &'b str 处于不变位置（inside &mut）,当 'b 被第一个参数锁死后,
    //第二个参数必须满足同样的 'b，也就是要求在传参时，在外部二者生命周期就相等
    fn set_one_strick<'a, 'b>(left: &'a mut &'b str, right: &'b str) {
        *left = right
    }

    //长生命周期
    let mut long: &'static str = "hello";
    {
        //短生命周期
        let short: &str = &String::from("world");
        //这段代码编译不过，set_one_strick中的第一个参数存在invariance，
        //当long被传入时，'b被锁定为'static。因此要求right的参数也是'static
        //但short的生命周期不是'static
        //set_one_strick(&mut long, short);
    }
    //这段代码就可以，二者的生命周期都是'static
    let long2: &'static str = "world";
    set_one_strick(&mut long, long2);
    println!("new value:{}", long);
}

/*
 *reborrow: 引用在函数传递的时候，往往会被通过reborrow转化，
 * 把原来的mut引用冻结，然后创建新的mut引用，
 * 过程中不会涉及到variance原则
 * */
#[test]
fn test_reborrow() {
    let mut raw = 32;
    {
        let ra = &raw;
        let ptr_ra = ra as *const i32 as *const u8;
        println!("address of ra:{:p}", ptr_ra);

        let rb = &raw;
        let ptr_rb = rb as *const i32 as *const u8;
        println!("address of rb:{:p}", ptr_rb);
    }

    //可写引用和可读引用都指向相同的内存
    let wa = &mut raw;
    let ptr_wa = wa as *const i32 as *const u8;
    println!("address of wa:{:p}", ptr_wa);

    //here reborrow,reborrow对wa创建新的引用，但是指向的不是wa，而是raw的内存地址
    //注意，此时wa被冻结，因此也不违背raw不能多个mut引用的原则
    let reb_of_wa = &mut *wa;
    let ptr_reb_of_wa = reb_of_wa as *const i32 as *const u8;
    println!("address of reborrow of wa:{:p}", ptr_reb_of_wa);

    //wa was frozen in the lifetime of reb_of wa
    //println!("wa was frozen:{}", *wa);

    println!("reb_of_wa points to value:{}", *reb_of_wa);
}
