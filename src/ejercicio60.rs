pub fn ejercicio60() {

    //TODO Sinfonía de Shadowing y Mutabilidad:
    // Declara una variable valor como i32. Transfórmala mediante shadowing en un f64. Luego,
    // hazla mutable. Realiza 3 operaciones aritméticas complejas con paréntesis.
    // Finalmente, conviértela de nuevo en un bool que indique si el resultado final es mayor a un valor constante definido al inicio. Imprime cada paso.

    const  CONSTANTE:i64=1999;
    let valor: i32 = 13;
    println!("Procedimiendo:{} i32",valor);
    let valor: f64 = valor as f64;
    println!("1. {} f64",valor);
    let mut valor: f64 = valor;
    println!("2. {} mut",valor);

    let resultado1 = (valor + 5.0) * 2.0;
    println!("3. ({valor}+5.0)*2.0={resultado1}");
    let resultado2 = (100.0 / 4.0) - (valor + 2.0);
    println!("4. (100.0/4.0)-({valor}) + 2.0)={resultado2}");
    let resultado3 = (8.0 * valor) + (20.0 / 5.0);
    println!("5.(8.0*{valor})+(20.0/5.0)={resultado3}");

    let resultadof:f64=resultado1 + resultado2+resultado3;
    println!("6.{}+{}+{}={}",resultado1,resultado2,resultado3,resultadof);
    let resultadof:bool=resultadof > CONSTANTE as f64;
    println!("Resultado Final:{resultadof}")

}