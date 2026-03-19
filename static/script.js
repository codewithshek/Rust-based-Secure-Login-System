document.addEventListener('DOMContentLoaded', () => {
    const authSection = document.getElementById('auth-section');
    const dashboardSection = document.getElementById('dashboard-section');
    const authForm = document.getElementById('auth-form');
    const usernameInput = document.getElementById('username');
    const passwordInput = document.getElementById('password');
    const formTitle = document.getElementById('form-title');
    const formSubtitle = document.getElementById('form-subtitle');
    const submitBtn = document.getElementById('submit-btn');
    const toggleLink = document.getElementById('toggle-link');
    const toggleText = document.getElementById('toggle-text');
    const messageDiv = document.getElementById('message');
    const displayName = document.getElementById('display-name');
    const logoutBtn = document.getElementById('logout-btn');

    let isLoginMode = true;

    // Check if already logged in
    const token = localStorage.getItem('token');
    if (token) {
        checkAuth(token);
    }

    // Toggle between Login and Register
    toggleLink.addEventListener('click', (e) => {
        e.preventDefault();
        isLoginMode = !isLoginMode;
        
        formTitle.textContent = isLoginMode ? 'Welcome Back' : 'Create Account';
        formSubtitle.textContent = isLoginMode ? 'Please enter your details to continue.' : 'Join us to experience the power of Rust.';
        submitBtn.textContent = isLoginMode ? 'Sign In' : 'Sign Up';
        toggleText.textContent = isLoginMode ? "Don't have an account?" : "Already have an account?";
        toggleLink.textContent = isLoginMode ? 'Sign Up' : 'Sign In';
        messageDiv.className = 'message';
        messageDiv.textContent = '';
    });

    // Handle Form Submission
    authForm.addEventListener('submit', async (e) => {
        e.preventDefault();
        
        const username = usernameInput.value;
        const password = passwordInput.value;
        const endpoint = isLoginMode ? '/api/login' : '/api/register';

        submitBtn.disabled = true;
        submitBtn.textContent = 'Processing...';

        try {
            const response = await fetch(endpoint, {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ username, password })
            });

            const data = await response.json();

            if (response.ok) {
                localStorage.setItem('token', data.token);
                localStorage.setItem('username', data.username);
                showDashboard(data.username);
            } else {
                showMessage(data.error || 'Something went wrong', true);
            }
        } catch (error) {
            showMessage('Error connecting to server', true);
        } finally {
            submitBtn.disabled = false;
            submitBtn.textContent = isLoginMode ? 'Sign In' : 'Sign Up';
        }
    });

    // Logout
    logoutBtn.addEventListener('click', () => {
        localStorage.removeItem('token');
        localStorage.removeItem('username');
        showAuth();
    });

    async function checkAuth(token) {
        try {
            const response = await fetch('/api/me', {
                headers: { 'Authorization': `Bearer ${token}` }
            });
            if (response.ok) {
                const data = await response.json();
                showDashboard(data.username);
            } else {
                localStorage.removeItem('token');
            }
        } catch (error) {
            console.error('Auth check failed', error);
        }
    }

    function showDashboard(username) {
        authSection.classList.add('hidden');
        dashboardSection.classList.remove('hidden');
        displayName.textContent = username;
    }

    function showAuth() {
        dashboardSection.classList.add('hidden');
        authSection.classList.remove('hidden');
        usernameInput.value = '';
        passwordInput.value = '';
    }

    function showMessage(text, isError) {
        messageDiv.textContent = text;
        messageDiv.className = `message ${isError ? 'error' : 'success'}`;
    }
});
