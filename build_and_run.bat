@echo off

echo Compiling TypeScript...
echo Checking Type information...
call npx tsc --noEmit
echo Build and Bundling...
call npx esbuild ts/index.ts --bundle --platform=browser --format=iife --target=es2020 --tsconfig=tsconfig.json --outfile=web/index.js

if errorlevel 1 (
    echo TypeScript compilation failed.
    pause
    exit /b 1
)

echo Compiling css...
call npx @tailwindcss/cli -i ./css/input.css -o ./web/index.css

echo Starting Rust server...
cargo run

pause