import { useEffect, useState } from 'react';
import { Link } from '@inertiajs/react';

interface Suggestion {
    id: string;
    label: string;
    kind: 'title' | 'name';
}

interface SuggestResponse {
    titles: Suggestion[];
    names: Suggestion[];
}

export default function SiteHeader() {
    const [query, setQuery] = useState('');
    const [results, setResults] = useState<SuggestResponse>({ titles: [], names: [] });

    useEffect(() => {
        if (query.trim().length < 2) {
            setResults({ titles: [], names: [] });
            return;
        }
        const controller = new AbortController();
        const timer = setTimeout(async () => {
            try {
                const response = await fetch(`/api/suggest?q=${encodeURIComponent(query)}`, {
                    signal: controller.signal,
                });
                if (response.ok) setResults(await response.json());
            } catch {
                // aborted
            }
        }, 120);
        return () => {
            clearTimeout(timer);
            controller.abort();
        };
    }, [query]);

    return (
        <header className="site-header">
            <Link className="site-header__brand" href="/">
                OpenIMDb
            </Link>
            <input
                className="site-header__search"
                type="search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder="Search titles and people"
                aria-label="Search titles and people"
            />
            {(results.titles.length > 0 || results.names.length > 0) && (
                <nav aria-label="Search suggestions">
                    {results.titles.map((item) => (
                        <Link key={item.id} href={`/titles/${item.id}`}>
                            {item.label}
                        </Link>
                    ))}
                    {results.names.map((item) => (
                        <Link key={item.id} href={`/names/${item.id}`}>
                            {item.label}
                        </Link>
                    ))}
                </nav>
            )}
        </header>
    );
}
