#!/bin/bash

echo "═══════════════════════════════════════════════════════════════"
echo "  CYBORG REC - DIAGNÓSTICO COMPLETO DE AUDIO"
echo "═══════════════════════════════════════════════════════════════"
echo ""

# Colores
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

echo "1. DISPOSITIVOS DE AUDIO DISPONIBLES"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

echo -e "${BLUE}MICRÓFONOS (Input Sources):${NC}"
pactl list short sources | grep -v ".monitor" | while read -r line; do
    id=$(echo "$line" | awk '{print $1}')
    device=$(echo "$line" | awk '{print $2}')
    status=$(echo "$line" | awk '{print $5}')
    
    if echo "$device" | grep -q "usb"; then
        echo -e "  ${GREEN}✓ USB Microphone${NC}"
        echo "    ID: $id"
        echo "    Device: $device"
        echo "    Status: $status"
    elif echo "$device" | grep -q "Mic1"; then
        echo -e "  • Internal Mic 1"
        echo "    ID: $id"
        echo "    Device: $device"
        echo "    Status: $status"
    elif echo "$device" | grep -q "Mic2"; then
        echo -e "  • Internal Mic 2"
        echo "    ID: $id"
        echo "    Device: $device"
        echo "    Status: $status"
    fi
    echo ""
done

echo -e "${BLUE}MONITORES (System Audio):${NC}"
pactl list short sources | grep ".monitor" | while read -r line; do
    id=$(echo "$line" | awk '{print $1}')
    device=$(echo "$line" | awk '{print $2}')
    status=$(echo "$line" | awk '{print $5}')
    
    if echo "$device" | grep -q "Speaker"; then
        echo -e "  ${GREEN}✓ Speaker Monitor (RECOMENDADO para System Audio)${NC}"
        echo "    ID: $id"
        echo "    Device: $device"
        echo "    Status: $status"
    elif echo "$device" | grep -q "HDMI"; then
        echo -e "  • HDMI Monitor"
        echo "    ID: $id"
        echo "    Device: $device"
        echo "    Status: $status"
    fi
    echo ""
done

echo ""
echo "2. DISPOSITIVO POR DEFECTO"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
DEFAULT_SOURCE=$(pactl get-default-source)
echo -e "Default source: ${YELLOW}$DEFAULT_SOURCE${NC}"
echo ""

echo ""
echo "3. PRUEBAS DE COMANDOS DE GRABACIÓN"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

# Obtener dispositivos
FIFINE=$(pactl list short sources | grep "usb" | grep -v ".monitor" | awk '{print $2}' | head -1)
INTERNAL_MIC=$(pactl list short sources | grep "Mic1" | grep -v ".monitor" | awk '{print $2}' | head -1)
SPEAKER_MONITOR=$(pactl list short sources | grep "Speaker" | grep ".monitor" | awk '{print $2}' | head -1)

echo -e "${BLUE}Dispositivos encontrados:${NC}"
echo "  Fifine USB: $FIFINE"
echo "  Internal Mic: $INTERNAL_MIC"
echo "  Speaker Monitor: $SPEAKER_MONITOR"
echo ""

echo -e "${YELLOW}IMPORTANTE: wf-recorder comportamiento${NC}"
echo ""
echo "  Cuando usas wf-recorder con --audio:"
echo ""
echo "  1. ${RED}SIN --audio-device:${NC}"
echo "     wf-recorder --audio"
echo "     → Usa el default source del sistema"
echo "     → Puede ser CUALQUIER micrófono activo"
echo ""
echo "  2. ${GREEN}CON --audio-device:${NC}"
echo "     wf-recorder --audio --audio-device=DEVICE"
echo "     → Usa EXACTAMENTE el device especificado"
echo "     → Es la forma CORRECTA de controlar la fuente"
echo ""

echo ""
echo "4. COMANDOS RECOMENDADOS"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""

echo -e "${GREEN}A. Grabar con FIFINE USB:${NC}"
if [ -n "$FIFINE" ]; then
    echo "   wf-recorder -g REGION -f output.mp4 --audio --audio-device=$FIFINE"
else
    echo -e "   ${RED}✗ Fifine no detectado${NC}"
fi
echo ""

echo -e "${GREEN}B. Grabar con MICRÓFONO INTERNO:${NC}"
if [ -n "$INTERNAL_MIC" ]; then
    echo "   wf-recorder -g REGION -f output.mp4 --audio --audio-device=$INTERNAL_MIC"
else
    echo -e "   ${RED}✗ Internal Mic no detectado${NC}"
fi
echo ""

echo -e "${GREEN}C. Grabar SOLO SISTEMA (SIN micrófonos):${NC}"
if [ -n "$SPEAKER_MONITOR" ]; then
    echo "   wf-recorder -g REGION -f output.mp4 --audio --audio-device=$SPEAKER_MONITOR"
    echo ""
    echo "   ${YELLOW}Verificación:${NC}"
    echo "   - El device DEBE contener '.monitor'"
    echo "   - El device NO debe ser un input de micrófono"
    echo "   - Solo captura audio que suena en el sistema"
else
    echo -e "   ${RED}✗ Speaker Monitor no detectado${NC}"
fi
echo ""

echo ""
echo "5. PROBLEMA PROBABLE"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo -e "${RED}Si grabas con micrófono incorrecto, el problema es:${NC}"
echo ""
echo "  1. La app NO está pasando --audio-device correctamente"
echo "  2. wf-recorder usa el default source (micrófono del PC)"
echo "  3. El config.selected_microphone no se está aplicando"
echo ""
echo -e "${YELLOW}Solución:${NC}"
echo "  - SIEMPRE pasar --audio-device a wf-recorder"
echo "  - NUNCA usar solo --audio sin especificar device"
echo "  - Verificar que el device en el comando es el correcto"
echo ""

echo ""
echo "6. TEST MANUAL RÁPIDO"
echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
echo ""
echo "Prueba estos comandos manualmente para verificar:"
echo ""

if [ -n "$SPEAKER_MONITOR" ]; then
    echo -e "${GREEN}Test System Audio (5 segundos):${NC}"
    echo "  wf-recorder -g \"\$(slurp)\" -f /tmp/test-system.mp4 --audio --audio-device=$SPEAKER_MONITOR &"
    echo "  sleep 5"
    echo "  killall wf-recorder"
    echo "  mpv /tmp/test-system.mp4"
    echo ""
fi

if [ -n "$FIFINE" ]; then
    echo -e "${GREEN}Test Fifine USB (5 segundos):${NC}"
    echo "  wf-recorder -g \"\$(slurp)\" -f /tmp/test-fifine.mp4 --audio --audio-device=$FIFINE &"
    echo "  sleep 5"
    echo "  killall wf-recorder"
    echo "  mpv /tmp/test-fifine.mp4"
    echo ""
fi

echo "═══════════════════════════════════════════════════════════════"
echo "  FIN DEL DIAGNÓSTICO"
echo "═══════════════════════════════════════════════════════════════"
