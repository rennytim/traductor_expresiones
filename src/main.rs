use std::fs;
use std::process;

// Se define la constante global para el tamaño máximo de los arreglos[cite: 1].
// Esto limita la capacidad estática de nuestro "mini-compilador".
const MAX: usize = 100;

fn main() {
    let file_path = "entrada.txt";
    
    // ====================================================================
    // FASE 1: LECTURA DE ARCHIVO Y EXTRACCIÓN DE LA EXPRESIÓN
    // ====================================================================
    let content = match fs::read_to_string(file_path) {
        Ok(c) => c,
        // Caso borde: Si el archivo no existe o hay error de lectura[cite: 1].
        Err(_) => {
            eprintln!("Error: No se pudo encontrar o leer el archivo '{}'.", file_path);
            process::exit(1);
        }
    };

    let mut lines = content.lines();
    // Extraemos la primera línea y limpiamos espacios alrededor.
    let primera_linea = lines.next().unwrap_or("").trim();
    
    // Caso borde: Expresión vacía[cite: 1].
    if primera_linea.is_empty() {
        eprintln!("Error: La expresión está vacía.");
        process::exit(1);
    }

    // Eliminamos la etiqueta "EXPRESION=" y cualquier espacio interno[cite: 1].
    let expresion = primera_linea.replace("EXPRESION=", "").replace(" ", "");

    // ====================================================================
    // FASE 2: CARGA DE LA TABLA DE SÍMBOLOS (ARREGLOS PARALELOS)
    // ====================================================================
    // En lugar de objetos, usamos 3 arreglos paralelos. Todos comparten el mismo índice[cite: 1].
    let mut sym_chars: [char; MAX] = ['\0'; MAX]; // Almacena el carácter (ej. 'A', '+')
    let mut sym_types: [i32; MAX] = [0; MAX];     // 0 representa OPERANDO, 1 representa OPERADOR
    let mut sym_precs: [i32; MAX] = [0; MAX];     // Nivel de precedencia (0, 1, 2)
    let mut sym_count: usize = 0;                 // Rastrea cuántos símbolos reales hemos guardado

    for line in lines {
        let line = line.trim();
        if line.is_empty() { continue; } // Ignora líneas en blanco
        
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() >= 3 {
            // Extrae el carácter, el tipo y la precedencia de la línea CSV
            if let Some(c) = parts[0].trim().chars().next() {
                sym_chars[sym_count] = c;
                // Si el texto es "OPERANDO", asignamos 0. Si no, asumimos que es "OPERADOR" (1).
                sym_types[sym_count] = if parts[1].trim() == "OPERANDO" { 0 } else { 1 };
                sym_precs[sym_count] = parts[2].trim().parse().unwrap_or(0);
                sym_count += 1; // Avanzamos el contador estático
            }
        }
    }

    // ====================================================================
    // FASE 3: ANÁLISIS LÉXICO (GENERACIÓN DE TOKENS)
    // ====================================================================
    // Arreglos paralelos para construir la secuencia de tokens de la expresión evaluada[cite: 1].
    let mut tok_chars: [char; MAX] = ['\0'; MAX];
    let mut tok_types: [i32; MAX] = [0; MAX];
    let mut tok_precs: [i32; MAX] = [0; MAX];
    let mut tok_count: usize = 0;

    // Recorremos la expresión matemática letra por letra[cite: 1].
    for c in expresion.chars() {
        let mut found = false;
        
        // Por cada carácter, buscamos sus "metadatos" en la tabla de símbolos[cite: 1].
        for i in 0..sym_count {
            if sym_chars[i] == c {
                tok_chars[tok_count] = sym_chars[i];
                tok_types[tok_count] = sym_types[i];
                tok_precs[tok_count] = sym_precs[i];
                tok_count += 1;
                found = true;
                break; // Rompemos el ciclo interno al encontrar la coincidencia
            }
        }
        
        // Caso borde: Si buscamos en toda la tabla y no estaba (ej. un '$' o un número)[cite: 1].
        if !found {
            eprintln!("Error: Símbolo '{}' no está definido en la tabla de símbolos.", c);
            process::exit(1);
        }
    }

    // Impresión de la tabla de tokens formateada[cite: 1]
    println!("=== Tabla de tokens ===");
    println!("{:<10} {:<15} {:<15}", "Token", "Tipo", "Precedencia");
    for i in 0..tok_count {
        let tipo_str = if tok_types[i] == 0 { "OPERANDO" } else { "OPERADOR" };
        println!("{:<10} {:<15} {:<15}", tok_chars[i], tipo_str, tok_precs[i]);
    }

    println!("\nExpresion infija: {}", expresion);

    // ====================================================================
    // FASE 4: CONVERSIÓN INFIJA -> POSTFIJA (USANDO PILA)
    // ====================================================================
    // Arreglo para el resultado final y su contador[cite: 1].
    let mut postfix: [char; MAX] = ['\0'; MAX];
    let mut post_count: usize = 0;
    
    // Arreglo utilizado estrictamente como estructura LIFO (Último en entrar, primero en salir)[cite: 1].
    let mut stack: [char; MAX] = ['\0'; MAX];
    let mut stack_count: usize = 0; // stack_count actúa como el puntero del tope de la pila[cite: 1].

    for i in 0..tok_count {
        let token = tok_chars[i];
        let is_operador = tok_types[i] == 1;
        let prec = tok_precs[i];

        if !is_operador {
            // REGLA 1: Los operandos van directo a la expresión de salida[cite: 1].
            postfix[post_count] = token;
            post_count += 1;
        } else {
            // REGLA 2: Es un operador. Debemos verificar qué hay en la pila[cite: 1].
            while stack_count > 0 {
                // Leemos el operador que está en la cima de la pila (tope)
                let top_token = stack[stack_count - 1];
                let mut top_prec = 0;
                
                // Buscamos la precedencia del operador que está en la cima
                for j in 0..sym_count {
                    if sym_chars[j] == top_token {
                        top_prec = sym_precs[j];
                        break;
                    }
                }

                // CONDICIÓN CRÍTICA: Si el que está en la pila es "más fuerte" o igual[cite: 1]...
                if top_prec >= prec {
                    // ...lo sacamos de la pila y lo enviamos a la salida.
                    postfix[post_count] = top_token; 
                    post_count += 1;
                    stack_count -= 1; // "Desapilar" (reducimos el contador LIFO)
                } else {
                    // Si el operador nuevo es más fuerte, rompemos el ciclo para apilarlo encima.
                    break;
                }
            }
            // Insertamos el nuevo operador en la pila[cite: 1].
            stack[stack_count] = token;
            stack_count += 1; // "Apilar"
        }
    }

    // REGLA 3: Al terminar de leer toda la expresión, vaciamos lo que quede en la pila hacia la salida[cite: 1].
    while stack_count > 0 {
        postfix[post_count] = stack[stack_count - 1];
        post_count += 1;
        stack_count -= 1;
    }

    print!("Expresion postfija: ");
    for i in 0..post_count {
        print!("{}", postfix[i]);
    }
    println!();

    // ====================================================================
    // FASE 5: CONVERSIÓN INFIJA -> PREFIJA (Algoritmo Inverso)
    // ====================================================================
    // Para prefija, el truco algorítmico es leer la expresión de derecha a izquierda,
    // aplicar una lógica de pila muy similar (pero cambiando >= por > para mantener la asociatividad),
    // y al final, imprimir el resultado al revés.
    
    let mut prefix: [char; MAX] = ['\0'; MAX];
    let mut pre_count: usize = 0;
    let mut stack_pre: [char; MAX] = ['\0'; MAX];
    let mut stack_pre_count: usize = 0;

    // Iteramos al revés: de tok_count - 1 hasta 0.
    for i in (0..tok_count).rev() {
        let token = tok_chars[i];
        let is_operador = tok_types[i] == 1;
        let prec = tok_precs[i];

        if !is_operador {
            prefix[pre_count] = token;
            pre_count += 1;
        } else {
            while stack_pre_count > 0 {
                let top_token = stack_pre[stack_pre_count - 1];
                let mut top_prec = 0;
                for j in 0..sym_count {
                    if sym_chars[j] == top_token {
                        top_prec = sym_precs[j];
                        break;
                    }
                }
                // Nota: Aquí usamos estrictamente mayor (>) en lugar de mayor o igual (>=)
                if top_prec > prec {
                    prefix[pre_count] = top_token;
                    pre_count += 1;
                    stack_pre_count -= 1;
                } else {
                    break;
                }
            }
            stack_pre[stack_pre_count] = token;
            stack_pre_count += 1;
        }
    }
    
    // Vaciado de la pila final
    while stack_pre_count > 0 {
        prefix[pre_count] = stack_pre[stack_pre_count - 1];
        pre_count += 1;
        stack_pre_count -= 1;
    }

    // Como construimos la respuesta de derecha a izquierda, debemos imprimirla invertida.
    print!("Expresion prefija: ");
    for i in (0..pre_count).rev() {
        print!("{}", prefix[i]);
    }
    println!();
}