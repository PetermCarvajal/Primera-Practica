use crate::ejercicio1;

pub fn ejercicio56(){

    //TODO Usa placeholders avanzados: Investiga cómo imprimir un número en binario, hexadecimal y octal usando println.
    /*
    info
     Rust tiene Placeholders especiales tales como :
     '{}',Normal
     '{:+}',Fuerza +
     '{-}',Fuerza -
     '{:?}',Estructura Interna
     '{:#?}',Estructura Interna
     '{:b}',Binario
     '{:o}',Octal
     '{:x}',Hexadecimal
     '{:X}',Hex Mayús.
     '{:e}',Cientifica
     '{:E}',Cientifica MAY
     '{:.2}',Precisión Decimales
     '{:10}',Ancho (Padding)
     '{:<10}',Izquierda
     '{:>10}',Derecha
     '{:^10}',Centro
     '{:*^10}',Relleno Personalizado
     '{:#b}',Prefijo 0B
     '{:#o}',Prefijo 0o
     '{:#x}',Prefijo 0x
     '{:#X}',Prefijo 0X
     '{:010}', (0) a la izquierda
     '{:#010b}' Combinados Juntos
     '{#}', Indices Posicionales -> {0} {1} {0} -> println("{0} ama a {1}, {1} ama a {0}", "Ana", "Luis")
     '{nombre}',Argumentos Nombrados
     '{:08b}', Binario con Bytes -> println("{:08b}", 5); // 00000101
     '{:p}', Pointer ->let x = 10 -> println("{:p}", &x); -> 0x7ffee3c4aabc Imprime la Dirección de Memoria (&'x',Valor)referencia
     '\n', Nueva Linea
     '\\', BackSslash
     '\t', tab
     '\"', Comillas
     */

    let numeroconvertir:i32=13;

    println!("Número:{}\nNúmero en Binario:{:b}\nNúmero en Octal:{:o}\nNúmero en Hexadecimal:{:x}",numeroconvertir,numeroconvertir,numeroconvertir,numeroconvertir);

}