import { useState } from 'react';
import PropTypes from 'prop-types';

function App() {
    const [count, setCount] = useState(grosfifou);

    return (
        <div style={{ textAlign: 'center', marginTop: '50px', fontFamily: 'Arial, sans-serif' }}>
            <h1>{title}</h1>
            <p>Welcome to your new React application!</p>
            <div style={{ marginTop: '20px' }} data-testid="count-button-fifou">
                <button
                    onClick={() => setCount(count + 1)}
                    data-testid="count-button-click-fifou"
                    style={{
                        padding: '10px 20px',
                        fontSize: '16px',
                        cursor: 'pointer',
                        backgroundColor: '#61dafb',
                        border: 'none',
                        borderRadius: '5px',
                    }}
                >
                    Count: {count}
                </button>
            </div>
        </div>
    );
}

App.propTypes = {
    title: PropTypes.string,
    foobarbaz: PropTypes.number,
};

App.defaultProps = {
    title: 'React 18 + Webpack 5 + SWC',
    foobarbaz: 0,
};

export default App;

