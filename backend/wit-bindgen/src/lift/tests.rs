use super::Lift;

#[test]
fn same_length_and_capacity_goes_through_a_boxed_slice() {
    let source = "let v = _rt::Vec::from_raw_parts(p.cast(), len3, len3);";
    let expected = "let v = ::alloc::boxed::Box::<[_]>::from_raw(::core::ptr::slice_from_raw_parts_mut(p.cast(), len3)).into_vec();";
    assert_eq!(Lift(source).rewritten(), expected);
}

#[test]
fn an_error_implements_cores_trait() {
    let source = "impl std::error::Error for Refused {}";
    let expected = "impl core::error::Error for Refused {}";
    assert_eq!(Lift(source).rewritten(), expected);
}

#[test]
fn a_different_capacity_is_left_alone() {
    let source = "Vec::from_raw_parts(f(a, b), len, cap) + 1";
    assert_eq!(Lift(source).rewritten(), source);
}
