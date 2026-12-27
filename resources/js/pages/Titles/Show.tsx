import { Head, Link } from '@inertiajs/react';
import RatingStars from '../../components/RatingStars';
import SiteHeader from '../../components/SiteHeader';
import type { Credit, Title } from '../../types';

interface Props {
    title: Title;
    credits: Credit[];
}

export default function ShowTitle({ title, credits }: Props) {
    return (
        <>
            <Head title={`${title.primary_title} (${title.start_year ?? '—'}) — OpenIMDb`} />
            <SiteHeader />
            <main className="page-layout">
                <h1 className="page-layout__title">
                    {title.primary_title} {title.start_year && <span>({title.start_year})</span>}
                </h1>
                <p className="title-card__meta">
                    {title.title_type} · {title.runtime_minutes ?? '—'} min · {title.imdb_id}
                </p>
                <RatingStars rating={title.average_rating} votes={title.num_votes} />
                {title.plot_outline && <p style={{ marginBlockStart: '1rem' }}>{title.plot_outline}</p>}
                <section className="page-layout__section" style={{ marginBlockStart: '2rem' }}>
                    <h2 className="page-layout__title">Cast & Crew</h2>
                    <div className="card-grid">
                        {credits.map((credit) => (
                            <div className="person-card" key={credit.id}>
                                {credit.name && (
                                    <Link className="person-card__name" href={`/names/${credit.name.imdb_id}`}>
                                        {credit.name.primary_name}
                                    </Link>
                                )}
                                <span className="person-card__role">
                                    {credit.category}
                                    {credit.characters ? ` · ${credit.characters}` : ''}
                                </span>
                            </div>
                        ))}
                    </div>
                </section>
            </main>
        </>
    );
}
