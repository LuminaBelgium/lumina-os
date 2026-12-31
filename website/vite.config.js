import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
export default defineConfig({plugins:[react()],base:'/',envPrefix:['VITE_','PUBLIC_'],build:{outDir:'dist',sourcemap:false},server:{host:'0.0.0.0'}});
