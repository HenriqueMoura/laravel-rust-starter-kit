export type PaginationLink = {
    url: string | null;
    label: string;
    page?: number;
    active: boolean;
};

// The JSON shape of `paginate(..)` in Laravel for Rust.
export type Paginated<T> = {
    data: T[];
    current_page: number;
    from: number | null;
    to: number | null;
    total: number;
    per_page: number;
    last_page: number;
    path: string;
    first_page_url: string;
    last_page_url: string;
    prev_page_url: string | null;
    next_page_url: string | null;
    links: PaginationLink[];
};
