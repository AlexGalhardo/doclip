import { defineConfig } from 'astro/config';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
    site: 'https://alexgalhardo.github.io',
    base: '/doclip',
    output: 'static',
    vite: {
        plugins: [tailwindcss()],
    },
});
