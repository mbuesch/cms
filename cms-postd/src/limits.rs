// -*- coding: utf-8 -*-
//
// Simple CMS
//
// Copyright (C) 2011-2024 Michael Büsch <m@bues.ch>
//
// Licensed under the Apache License version 2.0
// or the MIT license, at your option.
// SPDX-License-Identifier: Apache-2.0 OR MIT

use std::time::Duration;

pub const PY_POST_BACKEND_TIMEOUT: Duration = Duration::from_secs(10);

#[allow(dead_code)]
pub const PY_POST_BACKEND_CPUTIME_FACT: f64 = 2.0;

// vim: ts=4 sw=4 expandtab
