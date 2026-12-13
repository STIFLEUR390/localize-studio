import { useTranslation } from 'react-i18next'

export function App() {
  const { t } = useTranslation()
  return (
    <section>
      <h1>{t('home.title')}</h1>
      <p>Hardcoded welcome text</p>
      <button title="Save changes">{t('actions.save')}</button>
    </section>
  )
}
