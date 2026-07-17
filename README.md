# Traductor de expresiones

Este proyecto es una implementación en Rust de un pequeño traductor de expresiones matemáticas. Lee una expresión en notación infija, la convierte a notación postfija y prefija, y muestra una tabla de tokens basada en una tabla de símbolos definida en un archivo de entrada.

## ¿Qué hace?

El programa:

- Lee una expresión desde el archivo `entrada.txt`
- Carga una tabla de símbolos con operadores y operandos
- Genera una tabla de tokens
- Convierte la expresión a:
  - Notación postfija
  - Notación prefija

## Requisitos

- Rust
- Cargo

## Estructura del proyecto

- `src/main.rs`: lógica principal del programa
- `entrada.txt`: archivo de entrada con la expresión y la tabla de símbolos
- `Cargo.toml`: configuración del paquete Rust

## Cómo usar

1. Asegúrate de tener Rust instalado.
2. Abre el archivo `entrada.txt` y define la expresión y los símbolos.
3. Ejecuta el programa con:

```bash
cargo run
```

## Formato del archivo de entrada

El archivo `entrada.txt` debe tener:

- La primera línea con la expresión en formato:

```text
EXPRESION=A+B*C
```

- Las líneas siguientes con los símbolos en formato CSV:

```text
A, OPERANDO,0
B, OPERANDO,0
C, OPERANDO,0
+, OPERADOR, 1
*, OPERADOR, 2
```

Cada línea debe contener:

- símbolo
- tipo (`OPERANDO` u `OPERADOR`)
- precedencia

## Ejemplo

Si el archivo `entrada.txt` contiene:

```text
EXPRESION=A+B*C
A, OPERANDO,0
B, OPERANDO,0
C, OPERANDO,0
+, OPERADOR, 1
*, OPERADOR, 2
```

La salida mostrará la tabla de tokens y las conversiones a postfix y prefix.

## Notas

Este proyecto está pensado como una demostración de conceptos básicos de análisis léxico y conversiones de expresiones matemáticas.
