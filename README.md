# Software Renderer OBJ (Rust)

Pequeño **renderizador por software** en Rust que carga un **modelo `.obj`**, recorre sus caras y lo dibuja como **triángulos rasterizados** en una ventana con **SDL2**.  
Incluye **sombreado Lambert** por cara, **wireframe** (aristas) y **controles de rotación/zoom** para simular 3D.

![Render](docs/render.png)

---

## ✨ Features

- Carga de modelos Wavefront **OBJ** (vértices `v` y caras `f`, triangulación tipo fan).
- **Rasterización** de triángulos con funciones de borde.
- **Sombreado** por normal de la cara (Lambert simple, luz direccional).
- **Wireframe** sobre el relleno para ver divisiones de piezas.
- **Rotación en tiempo real** con flechas (yaw/pitch), roll opcional, zoom y captura de pantalla.

---

## 🎮 Controles

- **← / →**: girar en **yaw** (izquierda/derecha)  
- **↑ / ↓**: girar en **pitch** (arriba/abajo)  
- **Q / E**: **roll** (opcional)  
- **Z / X**: **zoom** in/out  
- **R**: reset (ángulos + zoom)  
- **S**: screenshot → `docs/render.png`  
- **Esc** / cerrar ventana: salir

---

## 🧱 Estructura del repo

