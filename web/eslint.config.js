import tseslint from 'typescript-eslint';
export default tseslint.config({ ignores: ['dist', 'src/wasm'] }, ...tseslint.configs.strict);
