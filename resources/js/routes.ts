// The URLs of the routes in src/routes/web.rs, kept in one place for the frontend.

export const home = () => '/';
export const login = () => '/login';
export const logout = () => '/logout';
export const dashboard = () => '/dashboard';

export const users = {
    index: () => '/users',
    create: () => '/users/create',
    store: () => '/users',
    edit: (id: number) => `/users/${id}/edit`,
    update: (id: number) => `/users/${id}`,
    destroy: (id: number) => `/users/${id}`,
};

export const settings = {
    profile: () => '/settings/profile',
    password: () => '/settings/password',
    appearance: () => '/settings/appearance',
};
