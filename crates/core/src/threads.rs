//! Threads que nascem e morrem dentro de uma chamada.

use crate::load::Error;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread;

thread_local! {
    static SPAWNED: Cell<usize> = const { Cell::new(0) };
}

pub(crate) fn available() -> usize {
    thread::available_parallelism().map_or(1, |n| n.get())
}

/// Threads de uma carga, dado o pedido do código e o teto do servidor.
/// Zero significa "todas" no pedido e "sem teto" no teto.
pub fn allowed_threads(requested: usize, ceiling: usize) -> usize {
    match (requested, ceiling) {
        (_, 0) => requested,
        (0, _) => available().min(ceiling),
        _ => requested.min(ceiling),
    }
}

/// Teto a partir do texto de `datastat.threads`. Um valor inválido é erro do administrador que
/// quis limitar: vale uma thread.
pub fn ceiling_from_ini(value: Option<&str>) -> usize {
    match value.map_or("", str::trim) {
        "" => 0,
        text => text.parse().unwrap_or(1),
    }
}

/// Aplica `work` a cada item em até `threads` threads; os resultados saem na ordem dos itens.
/// A thread principal também trabalha, e sozinha se não for possível criar outras.
pub(crate) fn map<T: Send, R: Send>(
    items: Vec<T>,
    threads: usize,
    work: impl Fn(T) -> R + Sync,
) -> Result<Vec<R>, Error> {
    let count = items.len();
    let queue = Mutex::new(items.into_iter().enumerate());
    let results: Mutex<Vec<Option<R>>> = Mutex::new((0..count).map(|_| None).collect());
    // Nenhum cadeado fica preso enquanto `work` roda.
    let run = || loop {
        let next = queue.lock().unwrap_or_else(|e| e.into_inner()).next();
        let Some((index, item)) = next else { break };
        let result = work(item);
        results.lock().unwrap_or_else(|e| e.into_inner())[index] = Some(result);
    };

    let panicked = thread::scope(|scope| {
        let workers: Vec<_> = {
            // As threads herdam a máscara: os sinais do PHP ficam com a principal.
            let _blocked = signals::Blocked::new();
            (1..threads.min(count))
                .filter_map(|_| thread::Builder::new().spawn_scoped(scope, run).ok())
                .collect()
        };
        SPAWNED.set(SPAWNED.get() + workers.len());
        let mut panicked = catch_unwind(AssertUnwindSafe(run)).is_err();
        for worker in workers {
            panicked |= worker.join().is_err();
        }
        panicked
    });

    let results = results.into_inner().unwrap_or_else(|e| e.into_inner());
    let results: Vec<R> = results.into_iter().flatten().collect();
    if panicked || results.len() != count {
        return Err(Error::Internal("a worker thread failed".into()));
    }
    Ok(results)
}

/// Como `map`, para trabalho que pode falhar: o erro é o do primeiro item, na ordem.
pub(crate) fn try_map<T: Send, R: Send>(
    items: Vec<T>,
    threads: usize,
    work: impl Fn(T) -> Result<R, Error> + Sync,
) -> Result<Vec<R>, Error> {
    // Depois de uma falha, os itens seguintes não mudam o erro: não são calculados.
    let failed = AtomicUsize::new(usize::MAX);
    let done = map(items.into_iter().enumerate().collect(), threads, |(at, item)| {
        if at > failed.load(Ordering::SeqCst) {
            return None;
        }
        let result = work(item);
        if result.is_err() {
            failed.fetch_min(at, Ordering::SeqCst);
        }
        Some(result)
    })?;
    // Um item pulado vem sempre depois de um que falhou.
    done.into_iter().flatten().collect()
}

/// Threads criadas por `map` nas chamadas feitas pela thread atual. Serve aos testes.
#[doc(hidden)]
pub fn spawned_workers() -> usize {
    SPAWNED.get()
}

/// Teto para a soma dos custos dos trabalhos que rodam ao mesmo tempo.
pub(crate) struct Budget {
    limit: usize,
    used: Mutex<usize>,
    freed: Condvar,
}

/// Parte do orçamento em uso; volta quando sai de escopo, também em panic.
pub(crate) struct Permit<'a> {
    budget: &'a Budget,
    cost: usize,
}

impl Budget {
    pub fn new(limit: usize) -> Budget {
        Budget { limit, used: Mutex::new(0), freed: Condvar::new() }
    }

    /// Espera enquanto houver alguém dentro e a soma passar do limite. Um custo maior que o
    /// limite entra sozinho: nunca é recusado.
    pub fn acquire(&self, cost: usize) -> Permit<'_> {
        let mut used = self.used.lock().unwrap_or_else(|e| e.into_inner());
        while *used > 0 && used.saturating_add(cost) > self.limit {
            used = self.freed.wait(used).unwrap_or_else(|e| e.into_inner());
        }
        *used = used.saturating_add(cost);
        Permit { budget: self, cost }
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut used = self.budget.used.lock().unwrap_or_else(|e| e.into_inner());
        *used = used.saturating_sub(self.cost);
        self.budget.freed.notify_all();
    }
}

#[cfg(unix)]
mod signals {
    /// Bloqueia os sinais assíncronos enquanto existir.
    pub struct Blocked(libc::sigset_t);

    impl Blocked {
        pub fn new() -> Blocked {
            // SAFETY: os conjuntos são inicializados pela libc antes de serem lidos.
            unsafe {
                let mut all: libc::sigset_t = std::mem::zeroed();
                let mut old: libc::sigset_t = std::mem::zeroed();
                libc::sigfillset(&mut all);
                // Falhas de execução continuam chegando à própria thread.
                for signal in [libc::SIGSEGV, libc::SIGBUS, libc::SIGFPE, libc::SIGILL] {
                    libc::sigdelset(&mut all, signal);
                }
                libc::pthread_sigmask(libc::SIG_BLOCK, &all, &mut old);
                Blocked(old)
            }
        }
    }

    impl Drop for Blocked {
        fn drop(&mut self) {
            // SAFETY: restaura a máscara que `new` recebeu da libc.
            unsafe {
                libc::pthread_sigmask(libc::SIG_SETMASK, &self.0, std::ptr::null_mut());
            }
        }
    }
}

#[cfg(not(unix))]
mod signals {
    pub struct Blocked;

    impl Blocked {
        pub fn new() -> Blocked {
            Blocked
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};
    use std::time::Duration;

    #[test]
    fn try_map_stops_after_the_first_failure() {
        let calls = AtomicUsize::new(0);
        let result = try_map((0..10).collect(), 1, |i: u32| {
            calls.fetch_add(1, SeqCst);
            if i == 2 {
                Err(Error::Empty)
            } else {
                Ok(i)
            }
        });
        assert!(matches!(result, Err(Error::Empty)));
        assert_eq!(calls.load(SeqCst), 3);
    }

    #[test]
    fn try_map_returns_the_first_error_in_item_order() {
        for _ in 0..50 {
            let result = try_map((0..16).collect(), 8, |i: usize| {
                if i % 5 == 3 {
                    Err(Error::TooManyRows { max: i })
                } else {
                    Ok(i)
                }
            });
            assert!(matches!(result, Err(Error::TooManyRows { max: 3 })));
        }
    }

    #[test]
    fn map_counts_spawned_workers() {
        let before = spawned_workers();
        map((0..8).collect(), 1, |i: u32| i).unwrap();
        assert_eq!(spawned_workers() - before, 0);
        map((0..8).collect(), 4, |i: u32| i).unwrap();
        assert_eq!(spawned_workers() - before, 3);
    }

    #[test]
    fn budget_keeps_the_sum_under_the_limit() {
        let budget = Budget::new(7);
        let (now, peak) = (AtomicUsize::new(0), AtomicUsize::new(0));
        map((0..20).collect(), 6, |_: u32| {
            let _permit = budget.acquire(3);
            let total = now.fetch_add(3, SeqCst) + 3;
            peak.fetch_max(total, SeqCst);
            thread::sleep(Duration::from_millis(5));
            now.fetch_sub(3, SeqCst);
        })
        .unwrap();
        assert!(peak.load(SeqCst) <= 7, "{}", peak.load(SeqCst));
    }

    #[test]
    fn budget_lets_an_oversized_item_run_alone() {
        let budget = Budget::new(5);
        let now = AtomicUsize::new(0);
        let violated = AtomicBool::new(false);
        let done = map(vec![1, 100, 1, 1, 100, 1, 1, 1], 4, |cost: usize| {
            let _permit = budget.acquire(cost);
            let total = now.fetch_add(cost, SeqCst) + cost;
            // Acima do limite, só se estiver sozinho.
            violated.fetch_or(total > 5 && total != cost, SeqCst);
            thread::sleep(Duration::from_millis(5));
            now.fetch_sub(cost, SeqCst);
        })
        .unwrap();
        assert_eq!(done.len(), 8);
        assert!(!violated.load(SeqCst));
    }

    #[test]
    fn budget_is_released_on_panic() {
        let budget = Budget::new(5);
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _permit = budget.acquire(5);
            panic!("boom");
        }));
        assert!(result.is_err());
        drop(budget.acquire(5));
    }

    #[test]
    fn map_keeps_order() {
        let doubled = map((0..100).collect(), 6, |i: u32| i * 2).unwrap();
        assert_eq!(doubled, (0..100).map(|i| i * 2).collect::<Vec<u32>>());
    }

    #[test]
    fn map_turns_panic_into_error() {
        let result = map(vec![1, 2, 3, 4], 2, |i| {
            assert!(i != 3, "boom");
            i
        });
        assert!(matches!(result, Err(Error::Internal(_))));
    }

    #[test]
    fn ceiling_rules() {
        let cases = [((0, 0), 0), ((8, 2), 2), ((1, 0), 1), ((4, 0), 4)];
        for ((requested, ceiling), expected) in cases {
            assert_eq!(allowed_threads(requested, ceiling), expected, "{requested} {ceiling}");
        }
    }

    #[test]
    fn invalid_ini_value_means_one_thread() {
        let cases = [(None, 0), (Some(""), 0), (Some("0"), 0), (Some(" 4 "), 4)];
        for (value, expected) in cases.into_iter().chain([(Some("-1"), 1), (Some("abc"), 1)]) {
            assert_eq!(ceiling_from_ini(value), expected, "{value:?}");
        }
    }

    #[test]
    fn ceiling_never_raises_all() {
        assert_eq!(allowed_threads(0, 1), 1);
        assert_eq!(allowed_threads(0, available() + 8), available());
    }
}
