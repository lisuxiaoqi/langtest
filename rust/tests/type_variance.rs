/*
 子类型关系
 ▎ 父类型能用的地方，子类型也能用。
 A <: B  →  需要 B 的地方，可以用 A

 Variance
 ▎ 如果泛型类型的参数有子类型关系，那么泛型类型本身是否也有子类型关系。
 已知：A <: B
 问：F<A> 和 F<B> 之间有没有子类型关系？



 型变variance是泛型类型相对于其参数所具有的一种属性
 'a T   // 泛型类型，'a 和 T 是参数

 具体说
     参数有子类型关系：'long <: 'short

     问题：&'long T 和 &'short T 之间有什么关系？

    - 协变,covariant：关系保留 → &'long T <: &'short T
    - 逆变,contravariant：关系反转 → &'short T <: &'long T
    - 不变,invariant：关系消失 → 二者没有子类型关系


 在代码层面就是要求父泛型类型的地方，能不能使用子泛型类型。

 Rust中的型变定义为：
     Type                                Variance in 'a    Variance in T
     &'a T                                 covariant         covariant
     &'a mut T                             covariant         invariant
     *const T                                                covariant
     *mut T                                                  invariant
     [T] and [T; n]                                          covariant
     fn() -> T                                               covariant
     fn(T) -> ()                                             contravariant
     std::cell::UnsafeCell<T>                                invariant
     std::marker::PhantomData<T>                             covariant
     dyn Trait<T> + 'a                     covariant         invariant

*/
#[test]
fn test_variance() {
    //&'a T
    //'a协变， T协变
    {}
}
