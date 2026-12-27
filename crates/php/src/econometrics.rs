// O nome do parâmetro em Rust é o do argumento nomeado em PHP.
#![allow(non_snake_case)]

use crate::{array_key, column_list, core_error, fail};
use datastat_core::{Dataset as Data, Fit, Model};
use ext_php_rs::boxed::ZBox;
use ext_php_rs::flags::ClassFlags;
use ext_php_rs::prelude::*;
use ext_php_rs::types::ZendHashTable;
use std::sync::Arc;

/// Regressões sobre os dados já carregados; sai de `Dataset::econometrics()`.
#[php_class]
#[php(name = "DataStat\\Econometrics")]
#[php(flags = ClassFlags::Final)]
pub struct Econometrics {
    pub(crate) data: Arc<Data>,
    pub(crate) max_groups: usize,
}

// Os nomes dos parâmetros são os dos argumentos nomeados em PHP.
#[php_impl]
impl Econometrics {
    #[php(
        defaults(removeSingletons = true),
        optional = fixedEffects
    )]
    pub fn ols(
        &self,
        response: String,
        terms: &ZendHashTable,
        fixedEffects: Option<&ZendHashTable>,
        cluster: Option<String>,
        reference: Option<&ZendHashTable>,
        removeSingletons: bool,
    ) -> PhpResult<ZBox<ZendHashTable>> {
        let model = model(response, terms, fixedEffects, cluster, reference, removeSingletons)?;
        fit_table(&self.data.ols(&model).map_err(core_error)?)
    }

    #[php(defaults(removeSingletons = true), optional = fixedEffects)]
    #[allow(clippy::too_many_arguments)]
    pub fn ols_split(
        &self,
        split: String,
        response: String,
        terms: &ZendHashTable,
        fixedEffects: Option<&ZendHashTable>,
        cluster: Option<String>,
        reference: Option<&ZendHashTable>,
        removeSingletons: bool,
    ) -> PhpResult<ZBox<ZendHashTable>> {
        let model = model(response, terms, fixedEffects, cluster, reference, removeSingletons)?;
        let groups = self.data.ols_split(&split, &model, self.max_groups).map_err(core_error)?;
        let mut out = ZendHashTable::new();
        for (key, fit) in groups {
            let item = match fit {
                Ok(fit) => fit_table(&fit)?,
                Err(error) => {
                    let mut item = ZendHashTable::new();
                    item.insert("error", error.to_string())?;
                    item
                }
            };
            out.insert(array_key(&key), item)?;
        }
        Ok(out)
    }
}

fn model(
    response: String,
    terms: &ZendHashTable,
    fixed_effects: Option<&ZendHashTable>,
    cluster: Option<String>,
    reference: Option<&ZendHashTable>,
    remove_singletons: bool,
) -> PhpResult<Model> {
    let reference = reference
        .map(|table| {
            table
                .iter()
                .map(|(column, level)| {
                    let level = level
                        .string()
                        .or_else(|| level.long().map(|n| n.to_string()))
                        .ok_or_else(|| fail("reference: expected [column => level]"))?;
                    Ok((column.to_string(), level))
                })
                .collect::<PhpResult<Vec<_>>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(Model {
        response,
        terms: column_list(terms)?,
        fixed_effects: fixed_effects.map(column_list).transpose()?.unwrap_or_default(),
        cluster,
        reference,
        remove_singletons,
    })
}

fn fit_table(fit: &Fit) -> PhpResult<ZBox<ZendHashTable>> {
    let mut coefficients = ZendHashTable::new();
    for c in &fit.coefficients {
        let mut item = ZendHashTable::new();
        item.insert("estimate", c.estimate)?;
        item.insert("se", c.se)?;
        item.insert("t", c.t)?;
        item.insert("p", c.p)?;
        coefficients.insert(array_key(&c.name), item)?;
    }
    let mut removed = ZendHashTable::new();
    removed.insert("missing", fit.missing)?;
    removed.insert("singletons", fit.singletons)?;
    let mut collinear = ZendHashTable::new();
    for name in &fit.collinear {
        collinear.push(name.as_str())?;
    }
    let mut out = ZendHashTable::new();
    out.insert("coefficients", coefficients)?;
    out.insert("n", fit.n)?;
    out.insert("r2", fit.r2)?;
    out.insert("adjR2", fit.adj_r2)?;
    out.insert("withinR2", fit.within_r2)?;
    out.insert("clusters", fit.clusters)?;
    out.insert("removed", removed)?;
    out.insert("collinear", collinear)?;
    Ok(out)
}
