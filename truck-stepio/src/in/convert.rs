use super::*;
use crate::common::PartAttrs;

struct ShellConverter<'a> {
    table: &'a Table,
    vertices: Vec<Point3>,
    edges: Vec<CompressedEdge<Curve3D>>,
    vertex_indices: HashMap<u64, usize>,
    edge_indices: HashMap<u64, usize>,
}

impl<'a> ShellConverter<'a> {
    fn convert(
        table: &'a Table,
        shell: &ShellHolder,
    ) -> Result<CompressedShell<Point3, Curve3D, Surface>, StepConvertingError> {
        let mut converter = Self {
            table,
            vertices: Vec::new(),
            edges: Vec::new(),
            vertex_indices: HashMap::new(),
            edge_indices: HashMap::new(),
        };
        let faces = shell
            .cfs_faces
            .iter()
            .map(|face| {
                converter.face(face).map_err(|error| match entity_id(face) {
                    Some(id) => format!("failed to convert face #{id}: {error}").into(),
                    None => error,
                })
            })
            .collect::<Result<_, StepConvertingError>>()?;
        Ok(CompressedShell {
            vertices: converter.vertices,
            edges: converter.edges,
            faces,
        })
    }

    fn face(
        &mut self,
        face: &PlaceHolder<FaceAnyHolder>,
    ) -> Result<CompressedFace<Surface>, StepConvertingError> {
        let (face, orientation) = resolve_face(self.table, face)?;
        let step_surface = face.face_geometry.clone().into_owned(self.table)?;
        let mut surface = Surface::try_from(&step_surface)?;
        if !face.same_sense {
            surface.invert();
        }
        let mut boundaries = Vec::with_capacity(face.bounds.len());
        for bound in &face.bounds {
            if let Some(edges) = self.boundary(bound)? {
                boundaries.push(edges);
            }
        }
        Ok(CompressedFace {
            surface,
            boundaries,
            orientation,
        })
    }

    fn boundary(
        &mut self,
        bound: &PlaceHolder<FaceBoundHolder>,
    ) -> Result<Option<Vec<CompressedEdgeIndex>>, StepConvertingError> {
        let bound = resolve_holder(bound, &self.table.face_bound, "face bound")?;
        if let Some((id, vertex_loop)) = entity_id(&bound.bound).and_then(|id| {
            self.table
                .vertex_loop
                .get(&id)
                .map(|vertex_loop| (id, vertex_loop))
        }) {
            self.resolve_vertex_loop(vertex_loop)
                .map_err(|error| format!("failed to resolve VERTEX_LOOP #{id}: {error}"))?;
            // A point bound has no edge wire in a CompressedFace.
            return Ok(None);
        }
        let edge_loop = resolve_holder(&bound.bound, &self.table.edge_loop, "face loop")?;
        let mut edges = Vec::with_capacity(edge_loop.edge_list.len());
        for edge in &edge_loop.edge_list {
            let id = entity_id(edge).ok_or("expected a STEP edge ID in EDGE_LOOP")?;
            let (edge_id, orientation) = match self.table.oriented_edge.get(&id) {
                Some(edge) => {
                    let edge_id = entity_id(&edge.edge_element).ok_or_else(|| {
                        format!("expected an EDGE_CURVE reference in ORIENTED_EDGE #{id}")
                    })?;
                    (edge_id, edge.orientation == bound.orientation)
                }
                None => (id, bound.orientation),
            };
            let index = self
                .edge_index(edge_id)
                .map_err(|error| -> StepConvertingError {
                    format!("failed to convert EDGE_CURVE #{edge_id}: {error}").into()
                })?;
            edges.push(CompressedEdgeIndex { index, orientation });
        }
        if !bound.orientation {
            edges.reverse();
        }
        Ok(Some(edges))
    }

    fn resolve_vertex_loop(
        &self,
        vertex_loop: &VertexLoopHolder,
    ) -> Result<(), StepConvertingError> {
        let vertex = resolve_holder(
            &vertex_loop.loop_vertex,
            &self.table.vertex_point,
            "VERTEX_POINT",
        )?;
        if let Some(point) =
            entity_id(&vertex.vertex_geometry).and_then(|id| self.table.point_on_surface.get(&id))
        {
            point.basis_surface.clone().into_owned(self.table)?;
        } else {
            resolve_holder(
                &vertex.vertex_geometry,
                &self.table.cartesian_point,
                "point",
            )?;
        }
        Ok(())
    }

    fn edge_index(&mut self, id: u64) -> Result<usize, StepConvertingError> {
        if let Some(&index) = self.edge_indices.get(&id) {
            return Ok(index);
        }
        let edge = self.table.edge_curve.get(&id).ok_or("edge not found")?;
        let start = self.vertex_index(&edge.edge_start)?;
        let end = self.vertex_index(&edge.edge_end)?;
        let curve = edge.clone().into_owned(self.table)?.parse_curve3d()?;

        let index = self.edges.len();
        self.edges.push(CompressedEdge {
            vertices: (start, end),
            curve,
        });
        self.edge_indices.insert(id, index);
        Ok(index)
    }

    fn vertex_index(
        &mut self,
        vertex: &PlaceHolder<VertexPointHolder>,
    ) -> Result<usize, StepConvertingError> {
        let id = entity_id(vertex).ok_or("expected a VERTEX_POINT reference in EDGE_CURVE")?;
        if let Some(&index) = self.vertex_indices.get(&id) {
            return Ok(index);
        }
        let vertex = EntityTable::<VertexPointHolder>::get_owned(self.table, id)
            .map_err(|error| format!("failed to convert VERTEX_POINT #{id}: {error}"))?;
        let index = self.vertices.len();
        self.vertices.push(Point3::from(&vertex.vertex_geometry));
        self.vertex_indices.insert(id, index);
        Ok(index)
    }
}

fn entity_id<T>(placeholder: &PlaceHolder<T>) -> Option<u64> {
    match placeholder {
        PlaceHolder::Ref(Name::Entity(id)) => Some(*id),
        _ => None,
    }
}

fn resolve_holder<'a, T>(
    placeholder: &'a PlaceHolder<T>,
    entities: &'a HashMap<u64, T>,
    kind: &str,
) -> Result<&'a T, StepConvertingError> {
    match placeholder {
        PlaceHolder::Owned(holder) => Ok(holder),
        PlaceHolder::Ref(Name::Entity(id)) => entities
            .get(id)
            .ok_or_else(|| format!("failed to resolve {kind} #{id}").into()),
        PlaceHolder::Ref(name) => Err(format!("invalid {kind} reference {name:?}").into()),
    }
}

fn resolve_face<'a>(
    table: &'a Table,
    face: &'a PlaceHolder<FaceAnyHolder>,
) -> Result<(&'a FaceSurfaceHolder, bool), StepConvertingError> {
    let oriented_face = match face {
        PlaceHolder::Owned(FaceAnyHolder::FaceSurface(face)) => return Ok((face, true)),
        PlaceHolder::Owned(FaceAnyHolder::OrientedFace(face)) => face,
        PlaceHolder::Ref(Name::Entity(id)) => match table.oriented_face.get(id) {
            Some(face) => face,
            None => {
                return table
                    .face_surface
                    .get(id)
                    .map(|face| (face, true))
                    .ok_or_else(|| format!("face #{id} not found").into());
            }
        },
        PlaceHolder::Ref(name) => return Err(format!("invalid face reference {name:?}").into()),
    };
    let face = resolve_holder(
        &oriented_face.face_element,
        &table.face_surface,
        "face surface",
    )?;
    Ok((face, oriented_face.orientation))
}

impl Table {
    /// Constructs a `CompressedShell` from a STEP shell.
    ///
    /// Returns an error if an entity required by the shell cannot be resolved or converted.
    /// # Example
    /// ```
    /// use truck_stepio::r#in::{*, step_geometry::*};
    /// // read file
    /// let step_string = include_str!(concat!(
    ///     env!("CARGO_MANIFEST_DIR"),
    ///     "/../resources/step/occt-cube.step",
    /// ));
    /// // parse into Rust structs
    /// let table = Table::from_step(&step_string).unwrap();
    /// // take one shell (this is only one shell)
    /// let step_shell = table.shell.values().next().unwrap();
    /// // convert STEP shell to `CompressedShell`
    /// let cshell = table.to_compressed_shell(step_shell).unwrap();
    /// // The cube has 6 faces!
    /// assert_eq!(cshell.faces.len(), 6);
    /// ```
    pub fn to_compressed_shell(
        &self,
        shell: &impl StepShell,
    ) -> Result<CompressedShell<Point3, Curve3D, Surface>, StepConvertingError> {
        shell.to_compressed_shell(self)
    }

    /// Constructs `CompressedShell`s of `truck` from `ShellBasedSurfaceModel` in STEP file
    pub fn to_compressed_shells(
        &self,
        shells: &ShellBasedSurfaceModelHolder,
    ) -> Result<Vec<CompressedShell<Point3, Curve3D, Surface>>, StepConvertingError> {
        let mut res = Vec::new();
        for place_holder in &shells.sbsm_boundary {
            let PlaceHolder::Ref(Name::Entity(idx)) = place_holder else {
                return Err("failed to reference an element of `sbsm_boundary`".into());
            };
            if let Some(shell) = self.shell.get(idx) {
                res.push(self.to_compressed_shell(shell)?);
            } else if let Some(oriented_shell) = self.oriented_shell.get(idx) {
                res.push(self.to_compressed_shell(oriented_shell)?);
            } else {
                return Err(format!("failed to resolve shell #{idx} in `sbsm_boundary`").into());
            }
        }
        Ok(res)
    }

    /// Constructs `CompressedSolid` of `truck` from `ManifoldSolidBrep` in STEP file
    /// # Example
    /// ```
    /// use truck_stepio::r#in::{*, step_geometry::*};
    /// truck_topology::prelude!(Point3, Curve3D, Surface);
    /// // read file
    /// let step_string = include_str!(concat!(
    ///     env!("CARGO_MANIFEST_DIR"),
    ///     "/../resources/step/occt-cube.step",
    /// ));
    /// // parse into Rust structs
    /// let table = Table::from_step(&step_string).unwrap();
    /// // take the solid
    /// let step_solid = table.manifold_solid_brep.values().next().unwrap();
    /// // convert STEP shell to `CompressedSolid`
    /// let csolid = table.to_compressed_solid(step_solid).unwrap();
    /// // Convert to truck `Solid`
    /// let solid = Solid::extract(csolid).unwrap();
    /// // The cube has 6 faces!
    /// assert_eq!(solid.boundaries()[0].len(), 6);
    /// ```
    pub fn to_compressed_solid(
        &self,
        solid: &ManifoldSolidBrepHolder,
    ) -> Result<CompressedSolid<Point3, Curve3D, Surface>, StepConvertingError> {
        let PlaceHolder::Ref(Name::Entity(outer_idx)) = &solid.outer else {
            return Err("failed to reference `solid.outer`".into());
        };
        let outer_shell = if let Some(step_shell) = self.shell.get(outer_idx) {
            self.to_compressed_shell(step_shell)
        } else if let Some(step_shell) = self.oriented_shell.get(outer_idx) {
            self.to_compressed_shell(step_shell)
        } else {
            Err(format!("failed to resolve shell #{outer_idx} in `solid.outer`").into())
        }?;
        let mut boundaries = vec![outer_shell];
        for shell in &solid.voids {
            let PlaceHolder::Ref(Name::Entity(void_idx)) = shell else {
                return Err("failed to reference an element of `solid.voids`".into());
            };
            let Some(oriented_shell) = self.oriented_shell.get(void_idx) else {
                return Err(format!(
                    "failed to resolve oriented shell #{void_idx} in `solid.voids`"
                )
                .into());
            };
            boundaries.push(self.to_compressed_shell(oriented_shell)?);
        }
        Ok(CompressedSolid { boundaries })
    }
}

#[derive(Clone, Debug, PartialEq, derive_more::From)]
pub enum NodeMatrix {
    Identity,
    Transform(Box<ItemDefinedTransformation>),
}

#[derive(Clone, Debug, PartialEq, derive_more::From)]
pub enum ProductShape {
    Shells(Vec<CompressedShell<Point3, Curve3D, Surface>>),
    Solid(CompressedSolid<Point3, Curve3D, Surface>),
    Matrix(Matrix4),
}

pub type ProductEntity = NodeEntity<Vec<ProductShape>, PartAttrs>;
pub type AssembleEntity = EdgeEntity<NodeMatrix, PartAttrs>;
pub type StepAssembly = Assembly<Vec<ProductShape>, PartAttrs, NodeMatrix, PartAttrs>;

impl TryFrom<&NodeMatrix> for Matrix3 {
    type Error = StepConvertingError;
    fn try_from(value: &NodeMatrix) -> Result<Self, Self::Error> {
        match value {
            NodeMatrix::Identity => Ok(Self::identity()),
            NodeMatrix::Transform(trans) => (&**trans).try_into(),
        }
    }
}

impl TryFrom<&NodeMatrix> for Matrix4 {
    type Error = StepConvertingError;
    fn try_from(value: &NodeMatrix) -> Result<Self, Self::Error> {
        match value {
            NodeMatrix::Identity => Ok(Self::identity()),
            NodeMatrix::Transform(trans) => (&**trans).try_into(),
        }
    }
}

impl ProductShape {
    pub fn try_from_index(idx: u64, table: &Table) -> Result<Self, StepConvertingError> {
        if let Some(step_solid) = table.manifold_solid_brep.get(&idx) {
            table.to_compressed_solid(step_solid).map(Into::into)
        } else if let Some(step_shells) = table.shell_based_surface_model.get(&idx) {
            table.to_compressed_shells(step_shells).map(Into::into)
        } else if table.axis2_placement_3d.contains_key(&idx) {
            let axis = EntityTable::<Axis2Placement3dHolder>::get_owned(table, idx)?;
            Ok(Matrix4::from(&axis).into())
        } else {
            Err("Unknown Shape".into())
        }
    }
}

impl Table {
    fn product_node_entity(
        &self,
        pds_idx: u64,
        pd: &ProductDefinitionHolder,
    ) -> Result<ProductEntity, StepConvertingError> {
        let PlaceHolder::Ref(Name::Entity(pdf_idx)) = &pd.formation else {
            return Err("failed to reference `product_definition.formation`".into());
        };
        let Some(pdf) = self.product_definition_formation.get(pdf_idx) else {
            return Err("failed to reference `prouct_definition_formation`".into());
        };
        let PlaceHolder::Ref(Name::Entity(p_idx)) = &pdf.of_product else {
            return Err("failed to reference `product_definition_formation.of_product`".into());
        };
        let Some(product) = self.product.get(p_idx) else {
            return Err("failed to reference `product`".into());
        };
        let attrs = PartAttrs {
            id: product.id.clone(),
            name: product.name.clone(),
            description: product.description.clone(),
        };

        let Some(sdr) = self.shape_definition_representation.values().find(|sdr| {
            let &PlaceHolder::Ref(Name::Entity(idx)) = &sdr.definition else {
                return false;
            };
            pds_idx == idx
        }) else {
            return Err("failed to find `shape_definition_representation` corresp. to `product_definition_shape`".into());
        };
        let PlaceHolder::Ref(Name::Entity(sr_idx)) = &sdr.used_representation else {
            return Err(
                "failed to reference `shape_definition_representation.used_representation`".into(),
            );
        };
        let Some(sr) = self.shape_representation.get(sr_idx) else {
            return Err("failed to reference `shape_representation`".into());
        };
        let shape = sr
            .items
            .iter()
            .map(|item| -> Result<_, StepConvertingError> {
                let id =
                    entity_id(item).ok_or("expected a STEP ID in shape_representation.items")?;
                ProductShape::try_from_index(id, self).map_err(|error| {
                    format!("failed to convert representation item #{id}: {error}").into()
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(NodeEntity { shape, attrs })
    }

    fn assy_node_entity(
        &self,
        pds_idx: u64,
        next_assy: &NextAssemblyUsageOccurrenceHolder,
    ) -> Result<(AssembleEntity, (u64, u64)), StepConvertingError> {
        let &PlaceHolder::Ref(Name::Entity(parent_idx)) = &next_assy.relating_product_definition
        else {
            return Err("failed to reference the parent node".into());
        };
        let &PlaceHolder::Ref(Name::Entity(child_idx)) = &next_assy.related_product_definition
        else {
            return Err("failed to reference the child node".into());
        };

        let attrs = PartAttrs {
            id: next_assy.id.clone(),
            name: next_assy.name.clone(),
            description: next_assy.description.clone(),
        };

        let Some(cdsr) = self
            .context_dependent_shape_representation
            .values()
            .find(|cdsr| {
                let &PlaceHolder::Ref(Name::Entity(idx)) = &cdsr.represented_product_relation
                else {
                    return false;
                };
                pds_idx == idx
            })
        else {
            return Err("".into());
        };

        let PlaceHolder::Ref(Name::Entity(srrwt_idx)) = &cdsr.representation_relation else {
            return Err("failed to reference `context_dependent_shape_representation.representation_relation`".into());
        };

        let Some(srrwt) = self
            .shape_representation_relationship_with_transformation
            .get(srrwt_idx)
        else {
            return Err("failed to reference `shape_representation_relationship`".into());
        };
        let idtf = srrwt.transformation_operator.clone().into_owned(self)?;

        let entity = AssembleEntity {
            matrix: NodeMatrix::Transform(idtf.into()),
            attrs,
        };

        Ok((entity, (parent_idx, child_idx)))
    }

    pub fn step_assy(&self) -> Result<StepAssembly, StepConvertingError> {
        let mut product_entities = Vec::<ProductEntity>::new();
        let mut indices_map = HashMap::<u64, usize>::new();
        let mut assy_nodes = Vec::<(AssembleEntity, (u64, u64))>::new();
        for (&pds_idx, pds) in &self.product_definition_shape {
            let &PlaceHolder::Ref(Name::Entity(idx)) = &pds.definition else {
                return Err("failed to reference `product_definition_shape.definition`".into());
            };
            if let Some(pd) = self.product_definition.get(&idx) {
                product_entities.push(self.product_node_entity(pds_idx, pd)?);
                indices_map.insert(idx, product_entities.len() - 1);
            } else if let Some(next_assy) = self.next_assembly_usage_occurrence.get(&idx) {
                assy_nodes.push(self.assy_node_entity(pds_idx, next_assy)?);
            }
        }

        let adjacency = assy_nodes
            .into_iter()
            .map(|(entity, (from, to))| {
                let from = *indices_map.get(&from)?;
                let to = *indices_map.get(&to)?;
                Some((from, to, entity))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or::<StepConvertingError>("failed to reference `product_definiion_shape`".into())?;

        StepAssembly::try_from_adjacency(product_entities, adjacency)
            .ok_or("maybe the graph has a cycle.".into())
    }
}

pub trait StepShell {
    fn to_compressed_shell(
        &self,
        table: &Table,
    ) -> Result<CompressedShell<Point3, Curve3D, Surface>, StepConvertingError>;
}

impl StepShell for ShellHolder {
    fn to_compressed_shell(
        &self,
        table: &Table,
    ) -> Result<CompressedShell<Point3, Curve3D, Surface>, StepConvertingError> {
        ShellConverter::convert(table, self)
    }
}

impl StepShell for OrientedShellHolder {
    fn to_compressed_shell(
        &self,
        table: &Table,
    ) -> Result<CompressedShell<Point3, Curve3D, Surface>, StepConvertingError> {
        let PlaceHolder::Ref(Name::Entity(idx)) = &self.shell_element else {
            return Err("failed to reference shell".into());
        };
        let Some(shell) = table.shell.get(idx) else {
            return Err(format!("failed to resolve oriented shell's element #{idx}").into());
        };
        let mut res = shell.to_compressed_shell(table)?;
        if !self.orientation {
            for face in &mut res.faces {
                face.orientation = !face.orientation;
            }
        }
        Ok(res)
    }
}

impl StepShell for ShellAnyHolder {
    fn to_compressed_shell(
        &self,
        table: &Table,
    ) -> Result<CompressedShell<Point3, Curve3D, Surface>, StepConvertingError> {
        match self {
            ShellAnyHolder::OrientedShell(shell) => shell.to_compressed_shell(table),
            ShellAnyHolder::Shell(shell) => shell.to_compressed_shell(table),
        }
    }
}
