pub fn ejercicio20(){

    //TODO (R18) Evalúa: ¿Es (5 > 3) Y (10 < 20)?

    let a:i32=5;
    let b:i32=3;

    let c:i32=10;
    let d:i32=20;

    let resultado1:bool=(a>b)&&(c<d);

    println!("¿Es ({}>{}) y ({}<{})={}?",a,b,c,d,resultado1);

}