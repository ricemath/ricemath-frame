\name{ricemathframe}
\alias{ricemathframe}
\alias{frame_local_stiffness}
\alias{frame_global_stiffness}
\alias{truss_global_stiffness}
\alias{truss_solve}
\alias{frame_solve}
\alias{bar_forces}
\alias{member_end_forces}
\alias{rmf_call_raw}
\alias{rmf_version}
\title{Plane frame and truss analysis over the ricemath-frame C library}
\description{
Each function calls the C library of the repository. A name is the name of the C function
without the prefix \code{rm_frame_}; add \code{_f32} for single precision.
Input that the library rejects gives an error of class \code{ricemath_frame_error}.
}
\usage{
frame_local_stiffness(e, a, i, l)
truss_solve(model)
frame_solve(model)
rmf_call_raw(id, values, single = FALSE)
rmf_version()
}
\arguments{
\item{e, a, i, l}{Modulus, area, second moment and length (consistent units).}
\item{model}{A list of numeric matrices: nodes, bars or members, supports, loads, member_loads.}
\item{id, values, single}{Function number, flat input values and the precision flag.}
}
\value{A numeric vector or matrix, or a list with \code{disp} and \code{react}.}
