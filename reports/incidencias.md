# 📋 Registro de Incidencias y Decisiones Metodológicas

**Fecha de generación:** 2026-03-30 15:12:33

## 🔧 Incidencias Técnicas

### 1. Formato de fechas

- **Problema:** Timestamps con zona horaria (-05:00)
- **Solución:** Extracción de fecha mediante split por 'T'
- **Impacto:** Mínimo, solo se usa la fecha para agrupación

### 2. Tiempo relativo aproximado

- **Problema:** Cálculo de tiempo basado en índice de fila
- **Solución:** Aproximación de 0.5 min entre muestras (30 seg)
- **Impacto:** Los gráficos son comparables pero no exactos en escala temporal

### 3. Valores atípicos

- **Problema:** No se implementó detección de outliers
- **Solución:** Se conservan todos los datos para transparencia
- **Impacto:** Puede afectar pendientes en días con mediciones erráticas

## 📝 Decisiones Metodológicas

1. **Lenguaje:** Rust para rendimiento y seguridad de tipos
2. **Agrupación:** Por fecha calendaria (00:00-23:59)
3. **Regresión:** Lineal simple (mínimos cuadrados)
4. **Visualización:** Gráficos separados + conjunto por día
5. **Trazabilidad:** Bitácora automática en cada transformación

## ✅ Validaciones Realizadas

- Archivo original preservado en data/raw/
- Columnas filtradas según especificación (4 columnas finales)
- Variables renombradas (field2→co2_ppm, field4→ch4_ppm)
- Segmentación por día completada
- Tiempo relativo calculado
- Gráficos generados para cada día
- Pendientes calculadas con R²
- Documentación técnica generada
