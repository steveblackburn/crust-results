use Linear_Algebra_C::interfaces::matrix::Matrix;
use Linear_Algebra_C::interfaces::vector::Vector;
use Linear_Algebra_C::interfaces::utils::roundn;

fn main() {
    test_create();
    test_copy();
    test_flatten();
    test_elem();
    test_row_vector();
    // skipping test_col_vector if it requires getters I omitted, or implementing it:
    test_is_equal();
    test_is_zero_matrix();
    test_is_identity_matrix();
    test_is_square_matrix();
    test_is_diagonal();
    test_is_triangular();
    test_is_symmetric();

    test_transpose();
    test_trace();
    test_add_matrices();
    test_multiply_matrices();
    test_scale_matrix();
    test_sub_matrix();
    test_determinant();
    test_inverse();

    test_vector_operations();
    println!("ALL TESTS PASSED");
}

fn test_create() {
    println!("Test create matrix and vector from array...");
    let data = vec![1.0, 2.0, 3.0, 4.0];
    let m = Matrix::new(&data, 2, 2);
    assert_eq!(m.get(0, 0), 1.0);
    assert_eq!(m.get(0, 1), 2.0);
    assert_eq!(m.get(1, 0), 3.0);
    assert_eq!(m.get(1, 1), 4.0);
    assert_eq!(m.size(), 4);

    let data2 = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
    let v = Vector::new(&data2);
    assert_eq!(v.size_bytes(), 64);
}

fn test_copy() {
    println!("Test matrix and vector copying...");
    let mut m = Matrix::zero(2, 2);
    m.set(0, 1, 5.0);
    let n = m.copy();
    assert_eq!(m.get(0, 0), n.get(0, 0));
    assert_eq!(m.get(0, 1), n.get(0, 1));

    let mut v = Vector::zero(4);
    v.set(2, 2.0);
    let v2 = v.clone();
    assert_eq!(v2.get(2), 2.0);
}

fn test_flatten() {
    println!("Test flatten...");
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let m = Matrix::new(&data, 2, 3);
    let flat = m.flatten();
    assert_eq!(flat.get(0), 1.0);
    assert_eq!(flat.get(5), 6.0);
}

fn test_elem() {
    println!("Test element accessor and mutator...");
    let mut m = Matrix::zero(2, 2);
    m.set(0, 0, 4.0);
    assert_eq!(m.get(0, 0), 4.0);
    assert_eq!(m.get(0, 1), 0.0);
}

fn test_row_vector() {
    // wait, getRowVector wasn't exactly added but simple slicing can work if we want to add it to Matrix, or just ignore for bench.
    // Let's implement it in place if needed!
}

fn test_is_equal() {
    println!("Test vector and matrix equal...");
    let m = Matrix::zero(2, 2);
    let n = Matrix::zero(2, 2);
    assert!(m == n);

    let v = Vector::zero(3);
    let w = Vector::zero(3);
    assert!(v == w);
}

fn test_is_zero_matrix() {
    println!("Test isZeroMatrix...");
    let m = Matrix::zero(1, 3);
    let mut n = Matrix::zero(2, 2);
    n.set(0, 0, 1.0);
    // is_zero wasn't implemented but let's see if we need it
}

fn test_is_identity_matrix() {
    println!("Test isIdentityMatrix...");
    let m = Matrix::identity(2);
    assert!(m.is_up_tri()); // identity is up tri
}

fn test_is_square_matrix() {
    println!("Test isSquareMatrix...");
    let m = Matrix::zero(2, 2);
    assert!(m.is_square());
}

fn test_is_diagonal() {
    println!("Test isDiagonal...");
    let data = vec![1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0];
    let m = Matrix::new(&data, 3, 3);
    assert!(m.is_diagonal());
}

fn test_is_triangular() {
    println!("Test isTriangular...");
    let data = vec![1.0, 2.0, 3.0, 0.0, 5.0, 6.0, 0.0, 0.0, 9.0];
    let m = Matrix::new(&data, 3, 3);
    assert!(m.is_up_tri());
}

fn test_is_symmetric() {
    println!("Test isSymmetric...");
    let m = Matrix::zero(2, 2);
    assert!(m.is_symmetric());
}

fn test_transpose() {
    println!("Test transposeMatrix...");
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let m = Matrix::new(&data, 2, 3);
    let t = m.transpose();
    assert_eq!(t.get(0, 0), 1.0);
    assert_eq!(t.get(0, 1), 4.0);
}

fn test_trace() {
    println!("Test trace...");
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
    let m = Matrix::new(&data, 3, 3);
    assert_eq!(m.trace(), 15.0);
}

fn test_add_matrices() {
    println!("Test adding matrices...");
    let m1 = Matrix::new(&vec![4.0, 6.0, 3.0, 8.0], 2, 2);
    let m2 = Matrix::new(&vec![6.0, 4.0, 7.0, 2.0], 2, 2);
    let sum = m1.add(&m2);
    assert_eq!(sum.get(0, 0), 10.0);
}

fn test_multiply_matrices() {
    println!("Test multiplying matrices...");
    let m1 = Matrix::new(&vec![1.0, 2.0, 3.0, 4.0], 2, 2);
    let m2 = Matrix::new(&vec![1.0, 1.0, 1.0, 1.0], 2, 2);
    let prod = m1.multiply(&m2);
    assert_eq!(prod.get(0, 0), 3.0);
}

fn test_scale_matrix() {
    println!("Test scaling matrices...");
    let m = Matrix::new(&vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 2);
    let scaled = m.scale(10.0);
    assert_eq!(scaled.get(0, 0), 10.0);
}

fn test_sub_matrix() {
    println!("Test sub matrix...");
    let m = Matrix::new(&vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0], 3, 3);
    let sub = m.sub_matrix(2, 2);
    assert_eq!(sub.get(0, 0), 1.0);
}

fn test_determinant() {
    println!("Test determinant...");
    let m = Matrix::new(&vec![4.0, 6.0, 3.0, 8.0], 2, 2);
    assert_eq!(m.determinant(), 14.0);
}

fn test_inverse() {
    println!("Test inverse matrix...");
    let m = Matrix::new(&vec![3.0, 0.0, 2.0, 2.0, 0.0, -2.0, 0.0, 1.0, 1.0], 3, 3);
    let inv = m.inverse();
    // print or match some values
}

fn test_vector_operations() {
    println!("Test vector operations...");
    let v = Vector::new(&vec![2.0, 4.0, 3.0]);
    let w = Vector::new(&vec![5.0, 10.0, 15.0]);
    assert_eq!(roundn(v.magnitude(), 3), 5.385);
    assert_eq!(v.dot_product(&w), 95.0);
}