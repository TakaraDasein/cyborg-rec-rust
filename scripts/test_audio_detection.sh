#!/bin/bash

echo "=== CYBORG REC - Audio Device Detection Test ==="
echo ""

echo "1. Testing MICROPHONE detection:"
echo "   Looking for USB devices first..."
DEVICE=$(pactl list short sources | grep "usb" | grep -v ".monitor" | awk '{print $2}' | head -1)
if [ -n "$DEVICE" ]; then
    echo "   ✓ Found USB microphone: $DEVICE"
else
    echo "   × No USB microphone found"
    echo "   Looking for input devices..."
    DEVICE=$(pactl list short sources | grep "input" | grep -v ".monitor" | awk '{print $2}' | head -1)
    if [ -n "$DEVICE" ]; then
        echo "   ✓ Found input device: $DEVICE"
    else
        echo "   × No input device found"
    fi
fi

echo ""
echo "2. Testing SYSTEM AUDIO detection:"
echo "   Looking for non-HDMI monitors..."
DEVICE=$(pactl list short sources | grep ".monitor" | grep -v "HDMI" | awk '{print $2}' | head -1)
if [ -n "$DEVICE" ]; then
    echo "   ✓ Found system monitor: $DEVICE"
else
    echo "   × No non-HDMI monitor found"
    echo "   Looking for any monitor..."
    DEVICE=$(pactl list short sources | grep ".monitor" | awk '{print $2}' | head -1)
    if [ -n "$DEVICE" ]; then
        echo "   ✓ Found monitor: $DEVICE"
    else
        echo "   × No monitor found"
    fi
fi

echo ""
echo "3. All available sources:"
pactl list short sources
