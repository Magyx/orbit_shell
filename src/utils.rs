macro_rules! eq_type {
    ($a:ty, $b:ty) => {
        {
            use $crate::utils::EqType;
            (&&&$crate::utils::Wrap::<($a, $b)>(::core::marker::PhantomData)).eq_type()
        }
    }
}

pub struct Wrap<T>(pub ::core::marker::PhantomData<fn(T) -> T>);

pub trait EqType {
    fn eq_type(&self) -> bool;
}

impl<A> EqType for &&Wrap<(A, A)> {
    fn eq_type(&self) -> bool {
        true
    }
}

impl<A, B> EqType for &Wrap<(A, B)> {
    fn eq_type(&self) -> bool {
        false
    }
}

mod tests {
    #[test]
    fn as_eq() {
        assert!(eq_type!(i32, i32));
    }
    
    #[test]
    fn as_ne() {
        assert!(!eq_type!(i32, u32));
    }
}
