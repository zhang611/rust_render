use glam::Vec3;

fn TestMath() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);

    let c = a + b;

    println!("{:?}", c);

    println!("{}", a.dot(b));

    println!("{:?}", a.cross(b));

    println!("{}", a.length());
}