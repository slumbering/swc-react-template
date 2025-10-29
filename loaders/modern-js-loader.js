import { Compiler } from '@modern-js/swc-plugins';

const compiler = new Compiler({
    jsc: {
        parser: {
            syntax: 'ecmascript',
            jsx: true,
        },
        transform: {
            react: {
                runtime: 'automatic',
            },
        },
        target: 'es2015',
    },
    module: {
        type: 'commonjs',
    },
    extensions: {
        reactUtils: {
            removePropTypes: {
                mode: 'remove',
            },
        },
    },
});

export default async function (source) {
    const callback = this.async();
    const filename = this.resourcePath;

    try {
        // Remove data-test attributes from JSX before transformation
        const cleanedSource = source.replace(/\s+data-test(?:id)?=\{[^}]+\}/g, '')
            .replace(/\s+data-test(?:id)?="[^"]*"/g, '')
            .replace(/\s+data-test(?:id)?='[^']*'/g, '');

        const { code, map } = await compiler.transform(filename, cleanedSource);
        callback(null, code, map);
    } catch (err) {
        callback(err);
    }
}

