pub fn ejercicio21() {

    //TODO (R19) Evalúa: ¿Es (5 > 10) O (1 == 1)?

    let a:i32=5;
    let b:i32=10;

    let c:i32=1;
    let d:i32=1;

    let resultado:bool=(a>b)||(c==d);

    println!("Resultado: es ({}>{}) || ({}>{}) ={}",a,b,c,d,resultado);
}