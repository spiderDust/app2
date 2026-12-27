import { Head } from '@inertiajs/react';
import SiteHeader from '../components/SiteHeader';
import TitleCard from '../components/TitleCard';
import type { Title } from '../types';

interface Props {
    top_rated: Title[];
    popular: Title[];
}

export default function Home({ top_rated, popular }: Props) {
    return (
        <>
            <Head title="OpenIMDb — Ratings, reviews and where to watch" />
            <SiteHeader />
            <main className="page-layout">
                <section className="page-layout__section">
                    <h1 className="page-layout__title">Top Rated</h1>
                    <div className="card-grid">
                        {top_rated.map((title) => (
                            <TitleCard key={title.id} title={title} />
                        ))}
                    </div>
                </section>
                <section className="page-layout__section">
                    <h2 className="page-layout__title">Most Popular</h2>
                    <div className="card-grid">
                        {popular.map((title) => (
                            <TitleCard key={title.id} title={title} />
                        ))}
                    </div>
                </section>
            </main>
        </>
    );
}
