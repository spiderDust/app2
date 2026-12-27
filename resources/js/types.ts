export interface Title {
    id: number;
    imdb_id: string;
    title_type: string;
    primary_title: string;
    original_title: string;
    start_year: number | null;
    end_year: number | null;
    runtime_minutes: number | null;
    tagline: string | null;
    plot_outline: string | null;
    primary_image_url: string | null;
    average_rating: number | null;
    num_votes: number;
}

export interface Name {
    id: number;
    imdb_id: string;
    primary_name: string;
    birth_year: number | null;
    death_year: number | null;
    biography: string | null;
    primary_image_url: string | null;
}

export interface Credit {
    id: number;
    title_id: number;
    name_id: number;
    category: string;
    characters: string | null;
    ordering: number;
    name?: Name;
    title?: Title;
}
